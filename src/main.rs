use std::io;

#[derive(Debug, PartialEq)]
enum ChineseConverError {
    OutOfRange
}

impl std::fmt::Display for ChineseConverError{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result{//这个result是fmt模块里专门格式化的resule
        match self {

            ChineseConverError::OutOfRange => write!(f, "数字超出支持范围")

        }
    }
}

const DIGIT_TABLE: [&str; 10] = ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖"];
const UNIT_TABLE: [&str; 8] = ["", "拾", "佰", "仟", "万", "拾", "佰", "仟"];


fn num_to_upper_chinese(mut num: u32) -> Result<String, ChineseConverError> {
                                       
    let max_digit_count: usize = UNIT_TABLE.len();
    let max_allow = 10_u32.pow(max_digit_count as u32)-1;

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