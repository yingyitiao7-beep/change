use std::io;

// 将0‑9数字转为单个大写汉字
fn digit_to_chinese(d: u32) -> &'static str {/*这是一个生命周期 早在一开始程序开始时 所有的返回值（-> 在这个符号后面的） 就已经开始加载占用内存了‘所有带有双引号的’ */
                               /*我们为什么要用生命周期，因为只要是返回值的引用就必须牵扯生命周期，就像一把剑他要知道剑砍的人还能活多久 */
/*首先我们还是先定义一个函数 依旧含参d为32位无符号整型 先直接把值给d 然后match读取d里面的值 然后从上往下依次对比，符合哪个最后输出的就是哪个值对应的返回值 */
    match d {
        0 => "零",
        1 => "壹",
        2 => "贰",
        3 => "叁",
        4 => "肆",
        5 => "伍",
        6 => "陆",
        7 => "柒",
        8 => "捌",
        9 => "玖",
        _ => panic!("输入1-9"),//_ 他在match里面叫做通配模式，兜底分支，就是除了我们写过的类型剩下的所有类型，因为在match中有一条规则；就是穷尽匹配，必须覆盖所有可能出现的条件的值，一个都不能漏
                //就比如 我们在这里是1-9 而_就是除了1-9的所有数字
                //panic! 宏 作用就是程序立即崩溃停止运行，打印错误的信息
    }
}

// 单位
fn get_unit(pos: usize) -> &'static str {
    match pos {
        0 => "",
        1 => "拾",
        2 => "佰",
        3 => "仟",
        4 => "万",
        5 => "拾",
        6 => "佰",
        7 => "仟",
        _ => panic!("太大了"),
    }
}

// 主转换函数：u32数字 → 中文大写字符串
fn num_to_upper_chinese(mut num: u32) -> String {
/*函数名 mun_to_upper_chinese 输入参数mun 可变变量无符号32位整数， 返回类型是 String 证明返回后的结果必须是一整个字符串 */
    if num == 0 {
        return "零".to_string();
    }
    /*如果num的值等于0 那么就执行return 返回零 并把零的值换成string返回出去 */

    let mut result = String::new();//创建一个可变变量空的字符串 result
    let mut digits: Vec<u32> = Vec::new();//Vec<>数组，用来存放拆开之后的每一位数字
    /*数组在rust 里面有两种数组，分别为固定大小的数组 [t/n] 和动态数组 Vec<> 在动态数组里面，运行时长度可以变化可以.push()在结尾添加新元素
                                                                                       数据本体存放在内存堆
                                                                                       下标访问 从0开始
                                                                                       所有元素类型必须一样
                                                                                       可创建空的之后一点点往里放数据 */
    /*在这里这个数组相当于潜影贝，我们的代码处理数据就像漏斗，这个Vec就是潜影贝把数字本体按位存储下来，在通过下方程序取出组合 */

    while num > 0 {//while循环 基于布尔条件驱动 只要满足条件一直循环 当num > 0 时执行内容
    /*他和for循环的区别，while是先进行判断然后执行 for则是依据迭代器直到迭代器耗尽 */
        digits.push(num % 10);
        /*push()动态只针的位数添加器，把算出来的每一位数字存入digits数组的末尾保存起来
          为什么要用push()因为 到现在为止digits这个指针中没有任何值，当我们算完每一个num时不启用指针他们也不会保存到digits中，digits就是一个空盒子而num就是每次从数字身上掰下来的一块碎片 push就是把他给保存好
          %就是求余，除去右边的数字得到的余数，用来取出数字的最后一位，比如说digit是1234 先是12343 % 10 = 4 push就先存放4 然后num等于123知道num等于0
          先去判断条件 假如num = 1234 num%10 = 4 diigts[4], 123 digits[4,3] 这样必须低位在前高位在后面 */
        num = num / 10;
    }

    let mut last_is_zero = false;//名字 类型为bool就是布尔，只能存放两个值true(是) false(否) =这是初始值false，为下文遇见重复的零做准备

    // 从高位往低位遍历
    for i in (0..digits.len()).rev() {
    /*开始我们的for循环 先定义循环变量i usize是无符号尺寸的类型，专用于数组下标，长度，内存大小，则为永远大于等于0不可能是负数，数组下标不可能是负数
      .len 是一个方法，可以给vec数组字符串查询长度，返回的值一定是usize 也就表示从0开始到digite数组内的长度，但最终的结果-1 比如 [9,8,7] 输出的就是 0,1,2 
      .rev() 是把顺序反转，就变成 2,1,0 */
        let d = digits[i];//根据下标i，从数组digits中取出当前这一位数字，存入变量d 比如 digits =[5,0,0,1] i=3 -> digits[3]->d=1 ; i=2 -> digits[2]->d=0以此类推
        let pos = i;//pos 就是数字的数位信息 i=3 就说明是千位

        if d == 0 {//如果当前这一位数字d等于0 执行这个分支
            if !last_is_zero {//last_is_zero 是一个记忆标记开关 他默认是false 取反就是默认为true 就是第一个零打印 之后的不打印
                result.push_str("零");//把汉字零追加到结果result后面
                last_is_zero = true;//就是说，把开关打开 最后取反生成false 不成立
            }
        } else {//这个else对应的是if == 0 如果不是0就进入else
            result.push_str(digit_to_chinese(d));//调用函数把数字d(1-9)转换为汉字
            result.push_str(get_unit(pos));//根据pos位置等到汉字
            last_is_zero = false;//如果运行这条就是把 开关关闭 最后取反生成true 成立
        }
    }
    result//结束for循环
}

fn main() {
    println!("====阿拉伯数字转中文大写转换器====");
    println!("请输入一个数字：");

    loop {
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("读取输入失败");

        let input = input.trim();
        // 输入exit就退出程序
        if input.eq_ignore_ascii_case("exit") {//如果用户输入exit打印提示然后break跳出程序  | eq 等于 a.eq(b) 等于 a == b 判断两个字符串是否相等， ignore 忽略， case大小写
            println!("程序结束");
            break;
        }

        // 字符串解析数字
        match input.parse::<u32>() {// 先把上文处理后的纯净字符串拿出来，然后解析转换成u32位的，如果成功就返回ok失败则是err
            Ok(number) => {//转换成功的时候 就会把解析出来的数字存进number里面，类型u32
                let upper = num_to_upper_chinese(number);//把main里面的变量number，传输给我们函数的内部num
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