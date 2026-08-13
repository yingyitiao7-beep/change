use std::io;

#[derive(Debug, Clone)]
enum Token {
    Number(f64),
    Sub,
    Mul,
    Div,
    Add,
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
                        .parse()//
                        .map_err(|original_error| format!("无效数字：{}", num_buf))?;  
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
            .map_err(|original_error| format!("无效数字：{}", num_buf))?;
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

// 计算，先算乘除，再算加减
fn evaluate(tokens: &[Token]) -> Result<f64, String> {
    let mut add_sub_stack = Vec::new();
    let mut temp_val = match tokens[0] {
        Token::Number(n) => n,
        _ => unreachable!(),
    };

    // 遍历：优先计算 * /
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
        total = total + v ;
    }
    Ok(total)
}

// 顶层入口函数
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