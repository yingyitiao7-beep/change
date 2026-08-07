use std::io;
/*依旧是我们的老朋友，启用标准库里面io的输入模块 */

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 1.8 + 32.0
}
/*定义一个摄氏度转华氏度的函数 并设置参数c为64位浮点 执行完之后返回一个64位浮点数 */

fn main() {
    let mut buf = String::new();
    /*创建可变变量 buf 先创建一个空的字符串存放键盘的输入，并把值传给buf */
    println!("请输入摄氏度：");

    match io::stdin().read_line(&mut buf){
    /*我们先调用输入模块，然后开启键盘录入并把录入的值赋给buf 并把buf变成可变变量， 然后我们依次对比每一个分支
      读取成功了我们继续跑 赋值给ok的值是空的，反之就读取err */
        Ok(_) => {}
        Err(_) => {
            println!("失败 ");
            return;
        }
    }

    let input = buf.trim();
    /*我们在定义一个input 把buf去完空格的值在赋值给他 */
    let c: f64 = match input.parse::<f64>() {
    /*依旧是我们的老朋友parse 先把input的格式转换 转换成f64 当解析结束时运行下面的分支，成功了输出f64的num并把值返还给num在赋予给c，失败则是对应err 调用花括号里的内容*/
        Ok(num) => num,
        Err(_) => {
            println!("不是合法数字");
            return;
        }
    };

    let f = celsius_to_fahrenheit(c);
    /*最后我们在创建一个f 调用我们写好的函数并把 转换完 c 的值返回给公式 得出来的最终答案 在返回给 f */
    println!("{} ℃ → {} ℉", c, f);
}