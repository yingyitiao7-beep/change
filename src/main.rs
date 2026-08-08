use std::io;

fn num_to_upper_chinese(mut num: u32) -> String {
    if num == 0 {
        return "零".to_string();
    }

    let digit_table: [&str; 10] = ["零", "壹", "贰", "叁", "肆", "伍", "陆", "柒", "捌", "玖"];
    //数组[元素类型，元素个数] T：数组里面的数据类型； N：编译时就固定的长度，不能在运行时改变，读取元素，从下标0开始
    //长度n在编译的时候必须时常量数字，数组里的元素类型必须一样
    let unit_table: [&str; 8] = ["", "拾", "佰", "仟", "万", "拾", "佰", "仟"];

    let mut result = String::new();
    let mut digits: Vec<u32> = Vec::new();

    while num > 0 {
        digits.push(num % 10);
        num /= 10;
    }

    let mut last_is_zero = false;

    // 高位向低位遍历
    for i in (0..digits.len()).rev() {
        let d = digits[i];
        let pos = i;

        if d == 0 {
            if !last_is_zero {
                result.push_str("零");
                last_is_zero = true;
            }
        } else {
            result.push_str(digit_table[d as usize]);
            result.push_str(unit_table[pos]);
            last_is_zero = false;
        }
    }
    result
}

fn main() {
    println!("====阿拉伯数字转中文大写转换器====");
    println!("请输入一个数字；");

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
                let upper = num_to_upper_chinese(number);
                println!("阿拉伯数字：{}", number);
                println!("中文大写：{}", upper);
                println!("------------------------");
                println!("请继续输入数字(输入exit退出)：");
            }
            Err(_) => {
                println!("输入不是合法数字，请重新输入！输入exit退出");
            }
        }
    }
}