use std::io;

#[derive(Debug, Clone)]/*Clone 完整的复制一份独立的数据，新数据与旧数据互不影响，括号里面的东西都来自基准库，也就是各种方法 */
enum Token {/*Token 是令牌，算是拆分后的最小零件，告诉我们，在计算器里面只能有5种零件，一个令牌只能是5种里面的其中一种 */
    Number(f64),/*数字令牌，它可以携带数据在括号里面存放发f64类型的数据 */
    Add,
    Sub,
    Mul,
    Div,
}

fn tokenize(s: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut num_buf = String::new();

    for ch in s.chars() {
        match ch {
            '0'..='9' | '.' => {
                num_buf.push(ch);
            }
            '+' | '-' | '*' | '/' => {
                if !num_buf.is_empty() {
                    let num: f64 = num_buf
                        .parse()
                        .map_err(|_| format!("无效数字：{}", num_buf))?;
                    tokens.push(Token::Number(num));
                    num_buf.clear();
                }
                let op = match ch {
                    '+' => Token::Add,
                    '-' => Token::Sub,
                    '*' => Token::Mul,
                    '/' => Token::Div,
                    _ => unreachable!(),
                };
                tokens.push(op);
            }
            ' ' | '\t' => {}
            _ => return Err(format!("非法字符：{}", ch)),
        }
    }

    if !num_buf.is_empty() {
        let num: f64 = num_buf
            .parse()
            .map_err(|_| format!("无效数字：{}", num_buf))?;
        tokens.push(Token::Number(num));
    }

    match tokens.first() {
        Some(Token::Number(_)) => {}
        _ => return Err("表达式必须以数字开头".to_string()),
    }
    match tokens.last() {
        Some(Token::Number(_)) => {}
        _ => return Err("表达式必须以数字结尾".to_string()),
    }

    Ok(tokens)
}


fn evaluate(tokens: &[Token]) -> Result<f64, String> {
    let mut add_sub_stack = Vec::new();
    let mut temp_val = match tokens[0] {
        Token::Number(n) => n,
        _ => unreachable!(),
    };


    for chunk in tokens.windows(2).skip(1).step_by(2) {
        let op = &chunk[0];
        let next_num = match chunk[1] {
            Token::Number(n) => n,
            _ => return Err("语法错误".to_string()),
        };

        match op {
            Token::Mul => {
                temp_val = temp_val * next_num;
            }
            Token::Div => {
                if next_num == 0.0 {
                    return Err("除数不能为0".to_string());
                }
                temp_val = temp_val / next_num;
            }
            Token::Add => {
                add_sub_stack.push(temp_val);
                temp_val = next_num;
            }
            Token::Sub => {
                add_sub_stack.push(temp_val);
                temp_val = -next_num;
            }
            Token::Number(_) => return Err("语法错误".to_string()),
        }
    }

    let mut total = temp_val;
    for v in add_sub_stack {
        total += v;
    }
    Ok(total)
}

fn calc_expression(line: &str) -> Result<f64, String> {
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