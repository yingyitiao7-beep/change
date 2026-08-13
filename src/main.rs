use std::io;

#[derive(Debug, Clone)]/*Clone 完整的复制一份独立的数据，新数据与旧数据互不影响，括号里面的东西都来自基准库，也就是各种方法 */
enum Token {/*Token 是令牌，算是拆分后的最小零件，告诉我们，在计算器里面只能有5种零件，一个令牌只能是5种里面的其中一种 */
    Number(f64),/*数字令牌，它可以携带数据在括号里面存放发f64类型的数据 */
    Add,
    Sub,
    Mul,
    Div,
}

fn tokenize(s: &str) -> Result<Vec<Token>, String> {/* 创建一个tokenize名称的函数，作用是把输入的字符串拆成一串Token令牌，()括号代表函数的参数列表，s就是我们传进来的字符串，类型是str字符串切片，&用作引用
                                                       Result<Vec<Token>,String> 这是函数的返回值的完整类型，Result<成功类型，失败类型>
                                                       成功类型：<Vec<Token>> Vec 动态数组(向量)可以存很多东西，运行时长度可以变化
                                                                             Vec<>就像一个可以变换的篮子，一开始时空，遇到令牌就往里丢而 <> 是泛型告诉 Vec 这个篮子里面只能装 Token类型的数据 */
    let mut tokens = Vec::new();//创建一个吸纳的vec，用来存放每一个token
    let mut num_buf = String::new();//num_buf 数字缓冲区域，临时存放正在读取的数字字符，这个相当于一个临时的库

    for ch in s.chars() {//把字符串拆成一个个字符，循环遍历每一个字符ch，s.chars把字符串拆开，变成一个个字符的序列，每一轮循环从这个序列取出其中一个字符放到变量ch里面
        match ch {//开始判断
            '0'..='9' | '.' => {//如果是数字或小数点
                num_buf.push(ch);//就把这个字符追加到数字缓冲区num_buf里面
            }
            '+' | '-' | '*' | '/' => {//如果是符号的话
                if !num_buf.is_empty() {//如果缓冲区里面还有没处理完的数字字符
                    let num: f64 = num_buf//把缓冲区里面的字符串解析成f64浮点数
                        .parse()//
                        .map_err(|original_error| format!("无效数字：{}", num_buf))?;  //.map_err专门用来改造Result里面的错误，不改成功值，也就是说只处理err
                        /*.map_err就是修改err这个的返回值
                          |_|这是闭包，相当于一个的小函数，用完就扔，格式是 |函数列表|{函数体}，original_error是一个名称叫做：原始错误，是把err返回的错误更改
                          format！是格式化字符串宏，作用：把文字、变量拼接到一起，生成一个全新的String，"语法"：format!("文字字符串{}"， 变量)  */
                        /*？ 是专门给Result使用，只有返回Result的函数使用，两个作用，1立即终止当前这一段代码，后面代码不再执行2直接把这个值作为整个tokenize函数的返回值返回出去 */
                    tokens.push(Token::Number(num));//在tokens后面放一个元素，把这个令牌放到tokens数组的最后面，(num)就是解析完成之后得到的浮点数，我们把这个num塞到我们枚举Token中的Number里面
                    num_buf.clear();//清空缓冲区，如果不清空就会导数值致叠加出问题
                }
                let op = match ch {/*根据字符，选出对应的运算符Token */
                    '+' => Token::Add,
                    '-' => Token::Sub,
                    '*' => Token::Mul,
                    '/' => Token::Div,
                    _ => unreachable!(),//unreachable!永远执行不到的分支，编译器知道上面已经覆盖的全部情况
                };
                tokens.push(op);//将运算符加入tokens列表
            }
            ' ' | '\t' => {}//空格，tab，什么都不做，直接跳过
            _ => return Err(format!("非法字符：{}", ch)),//出现其他直接返回错误
        }
    }
    // 处理最后一个数字
    if !num_buf.is_empty() {//for循环结束，此时可能还有最后一组数字留在num_buf 、例如：1+2，循环处理完2之后，循环结束，还没把2压入tokens
        //如果num_buf不是空的
        let num: f64 = num_buf
            .parse()
            .map_err(|original_error| format!("无效数字：{}", num_buf))?;//将nim_buf 转换成功后的数据赋给num然后再把num打包成令牌，追加到tokens
        tokens.push(Token::Number(num));
    }

    // 简单语法检查：必须以数字开头、数字结尾
    match tokens.first() {//option 是没有东西表示没有出错只是没有，读取数组第一个元素
        Some(Token::Number(_)) => {}/*如果是some执行空语句，_是不读取数字的具体数值，只看类型是不是Number令牌 */
        _ => return Err("表达式必须以数字开头".to_string()),/*除正确之外的所有结果都返回这里 */
    }
    match tokens.last() {
        Some(Token::Number(_)) => {}
        _ => return Err("表达式必须以数字结尾".to_string()),
    }

    Ok(tokens)
}

// 计算，先算乘除，再算加减
fn evaluate(tokens: &[Token]) -> Result<f64, String> {/*evaluate 求值函数
                                                        输入token切片(只读，不消耗tokens)，输出result<f64,String> */
    let mut add_sub_stack = Vec::new();/*存放需要后面要统一加的数字，存放要做加减运算的数字栈，让算法，先乘除后加减，乘除完立刻出结果，然后放在temp_val，一旦碰到加号就把这一段乘除结果丢近add_sub_stack */
    let mut temp_val = match tokens[0] {/*temp_val变量名，临时值，用来算乘除的结果，把match匹配后得到的值，赋值给左边temp_val */
        Token::Number(n) => n,//如果是数字就返回n，然后返回tokens然后给temp+val
        _ => unreachable!(),
    };

    // 遍历：优先计算 * /
    for chunk in tokens.windows(2).skip(1).step_by(2) {/*tokens.windows 窗口迭代器，每次连续取出两个相邻的令牌，生成一个个长度2的切片chunk
                                                                            .skip 跳过第一个窗口，从下一个窗口开始遍历
                                                                            .step_by 步长等于2，没迭代一次，往后跳2个令牌，所以我们的格式永远是，数字、运算符、数字、运算符，我们的运算符一定是位于奇数并且每个运算符至运算一边不会重复
                                                                            循环里面的每一轮变量，是一个固定长度2的令牌切片 */
        let op = &chunk[0];//取出窗口第零号元素就是运算符
        let next_num = match chunk[1] {//窗口第二个元素，运算符后面的值，match拆开令牌如果是Number，取出里面的小数，赋值给next_num
            Token::Number(n) => n,
            _ => return Err("语法错误".to_string()),
        };

        match op {//判断是什么运算符
            Token::Mul => {//如果是乘法直接运算
                temp_val = temp_val * next_num;
            }
            Token::Div => {
                if next_num == 0.0 {
                    return Err("除数不能为0".to_string());
                }
                temp_val = temp_val / next_num;
            }
            Token::Add => {
                add_sub_stack.push(temp_val);//先把当前temp_val压入数字栈
                temp_val = next_num;
            }
            Token::Sub => {
                add_sub_stack.push(temp_val);
                temp_val = -next_num;
            }
            Token::Number(_) => return Err("语法错误".to_string()),
        }
    }

    let mut total = temp_val;//total存放总和的可变变量
    for v in add_sub_stack {//栈里面的第一个字，total就是 temp_val ,v就相当于add_sub_stack栈中存放的值
        total = total + v ;
    }
    Ok(total)
}

// 顶层入口函数
fn calc_expression(line: &str) -> Result<f64, String> {//开始整合，调用 tokenize分词，调用evaluate计算，然后返回结果result
    let tokens = tokenize(line)?;
    let res = evaluate(&tokens)?;
    Ok(res)
}

fn main() {
    println!("====四则混合计算器====");
    println!("示例：1 + 2 * 3 / 4   ； 2.5 + 3.5 * 2");
    println!("输入 exit 退出");

    loop {
        print!("> ");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("读取输入失败");
        let s = input.trim();

        if s.eq_ignore_ascii_case("exit") {
            println!("退出程序");
            break;
        }
        match calc_expression(s) {
            Ok(v) => println!("结果 = {}", v),
            Err(e) => println!("❌ {}", e),
        }
    }
}