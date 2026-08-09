use std::io;

#[derive(Debug, PartialEq)]
/*# + [] 是一套符号，#告诉编译器，接下来括号里的是一条属性指令 */
/*啥是属性宏，就是给我的类型贴一张指令贴纸，告诉编译器：自动帮我生成一批代码 */
/*这是个属性宏，给下面叫enum的做自动附加功能，debug允许我们用{:?}打印这个错误，调试看内部信息，PattialEq允许用 ==、!=对比两个错误是否相等 
  derive = 自动派生，编译器帮助我们自动生成代码，不需要我们手写*/
/*括号里面的是特征的名字 */ 
/*derver 只会作用于紧跟着下方的那个类型一次 */
enum ChineseConverError {
/*enum 枚举；是rust里面的关键字，就是告诉编译器现在我要定义一个枚举类型
ChineseConverError 我们自定义的错误类型名称，模仿系统ParseIntError */
    OutOfRange
    /*OutOfRange 枚举变体，代表其中一种错误：数值越界，相当于清单里面的选项 */
    
}

impl std::fmt::Display for ChineseConverError{
/*impl：给某个类型实现方法/特征(trait)、如果想要println!("{}",err)可以直接打印错误文字，必须实现Display，impl特征名 for 类型名 为这个类型实现一个特征
  std::fmt::Dispaly：显示特征、 std标准库里的fmt模块里的display 我们必须找到一份说明书，std只是一个大楼，fmt是房间号我们要用的东西叫做display，而display就是让花括号可以打印出文字
  for ChineseConverError 为我们自己写的这个错误枚举，实现Dispaly 的这套规则 */
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result{//这个result是fmt模块里专门格式化的resule
    /*这是Display特征规定必须实现的固定函数，难书的名字固定叫 fm，参数返回值格式固定
      &self 就是我们的错误对象，枚举实例本身，借用不获取所有权
      f: &mut std::fmt::Formaatter<'_> 输出的写入目标 "f" 是一个书写器，write！宏把文字写道f里面之后rust再把f的内容输出到控制台/字符串 f就是一张草稿纸，这张纸就是来自fmt的formatter
        '_  匿名生命周期，编译器自动推断生命周期
      -> std::fmt::Result 返回格式化结果，成功或者格式化失败 */ 
        match self {
            /*self 就是当前这个错误的实例，match self 判断现在是什么错误 */
            ChineseConverError::OutOfRange => write!(f, "数字超出支持范围")
            /*双冒号访问枚举变体， 并匹配给 write!
            write 是宏 把文字字符串写入到格式化器f里面，等到外面执行println!的时候 rust会调用这个fmt函数，取出这里的文字显示 */
        }
    }
}

const DIGIT_TABLE: [&str; 10] = ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖"];
const UNIT_TABLE: [&str; 8] = ["", "拾", "佰", "仟", "万", "拾", "佰", "仟"];
// const 用来定义编译期的的常量，在我们编译cargo build 的时候就已经算出来了。写进exe文档里面，在程序运行的时候不会再计算了
/*基础的用法：const常量名：类型 = 值
  必须去写完整的类型，不能省略
  绝对不可修改，没有mut
  值必须编译器确定
  命名规定：必须全部大写 用下划线区分单词

  相较于let， let是局部变量：在运行时才创建、 如果写在函数内部，每次调用函数，都会重新完整的在创建一份数组，会占用消耗栈内存、 可以加mut在运行时修改内容
  这个值的数组类型是这样的[&str; 10] 表示数组里面的每一个元素类型是字符串切片，一共有10个元素 */

//const MAX_DIGIT_COUNT: usize = UNIT_TABLE.len();
/*usize 是特殊的无符号整数类型： 他的大小跟随操作系统CPU架构
  专门两件事：数组下标，长度对应len() 他负责获取数组vec长度，返回时永远是usize 长度下标用usize，下标长度是几就返回几 */
//const MAX_ALLOW: u32 = 10_u32.pow(MAX_DIGIT_COUNT as u32) -1;
/*把alloow的类型变为u32 等号右边  10_u32 说明10是无符号的32位整数类型 .pow 求幂 也就是 10的max_digit_count 幂 
  as 是类型强制转换 ，把usize变成u32， 最后整体结果-1 返还给 allow */

// 返回 Result<String, &'static str>
fn num_to_upper_chinese(mut num: u32) -> Result<String, ChineseConverError> {
                                        /*result 返回值类型 如果ok就携带string 如果失败就携带 &'static str
                                          string 他是可变化，可增长的字符串，存放在堆内存 对比 &str string有着这份字符串的修改权，内容大变大变小，同时是一个结构体（也就是把好多的内容数据，整合打包，合成一个新的的自定义数据）
                                                 因为我们最后输出的结果需要不断的添加文字，他是一个变量
                                          &str  他只能借用 不能修改，不能追加*/
    //let unit_table: [&str; 4] = ["", "十", "百", "千"];
    let max_digit_count: usize = UNIT_TABLE.len();
    let max_allow = 10_u32.pow(max_digit_count as u32)-1;
    // 这两行代码可以直接打在函数里

    if num > max_allow {
        return Err(ChineseConverError::OutOfRange);
    }

    if num == 0 {
        return Ok("零".to_string());
    }

    let mut result: String = String::new();
    let mut digits: Vec<u32> = Vec::new();

    while num > 0 {
        digits.push(num % 10);
        num /= 10;
    }

    let mut last_is_zero = false;

    for i in (0..digits.len()).rev() {
        let d = digits[i];
        let pos = i;

        if d == 0 {
            if !last_is_zero {
                result.push_str("零");
                last_is_zero = true;
            }
        } else {
            result.push_str(DIGIT_TABLE[d as usize]);
            result.push_str(UNIT_TABLE[pos]);
            last_is_zero = false;
        }
    }

    Ok(result)
}

// 批量测试函数
//批量函数测试，就是准备大量使用数据，用循环自动调用函数，把所有案例跑完，观察是否正确
fn run_test() {
    let test_data: [u32; 9] = [0, 10, 105, 1005, 12345, 2008, 50000, 12345678, 123456789];
    println!("----------批量测试开始----------");
    for n in &test_data {//这里还是有点区别的，我们for循环依据的迭代器产出的东西不一样，这行代码中的迭代器产出的值是引用值u32 那我们赋予的值也是引用的，所以&n,是某事匹配，要拆开这个引用把u32拷贝给n，或者下方n用解引用*n
        match num_to_upper_chinese(*n) {
            Ok(out) => println!("{:9} → {}", n, out),
            Err(e) => println!("{:9} → [错误] {}", n, e),
        }
    }
    println!("----------批量测试结束----------\n");
}

fn main() {
    // 先执行批量测试
    run_test();

    println!("====阿拉伯数字转中文大写转换器====");
    println!("提示:最大支持九位数,输入exit退出");

    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("读取输入失败");

        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") {
            println!("程序结束");
            break;
        }

        match input.parse::<u32>() {
            Ok(number) => {
                // match解析Result
                match num_to_upper_chinese(number) {
                    Ok(upper_text) => {
                        println!("阿拉伯数字：{}", number);
                        println!("中文大写：{}", upper_text);
                    }
                    Err(err_msg) => {
                        match err_msg{
                            ChineseConverError::OutOfRange => println!("[数值越界]")
                        }
                        println!("转换失败:{}", err_msg);
                    }
                }
                println!("------------------------");
                println!("请继续输入数字(输入exit退出)：");
            }
            Err(_) => {
                println!("输入不是合法数字，请重新输入！输入exit退出");
            }
        }
    }
}