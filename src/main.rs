fn parse_int(val: &str) -> Result< u32, &'static str> {
    /*Result<T,E>是Rust内置标准枚举，专门用作安全错误处理，只有两种固定状态：Ok(T)操作成功 和 Err(E)操作失败
      解释成功返回算出的无符号整数      当失败时会返回一段文字信息 &'static str 是拥有全局永久生命周期的字符串引用 &只借用地址不拷贝字符串本体
      也就是，引用err后括号里的文字，编译后直接放进程序只读内存，程序不关，它就一直在
      生命周期是 Rust用来管控引用&什么时候有效、什么时候被销毁的标签*/
    /*开始函数体，函数名为parse_int，括号是规划范围，括号里是参数也就是具体的规则，val是在函数里面参数的变量名，str就是文字类型，而&就是借用这个文本的使用权
      也就是调用输入的文字，把这个整体的过程打包给 parse_int 然后->为返回值，强制将返回的类型规范成u32，也就是无符号整型 */
    let mut result: u32 = 0;
    /*现在创建一个变量，并为result变为可变变量，默认的变量不可变，而且必须初始化也就是赋值并标注类型，
      将result 变为可变变量同时规范为u32类型，并且把初始值赋为0，为下文公式铺垫 */
    for ch in val.trim().chars() {
    /*在rust里for循环只能用来遍历迭代器（迭代器调用.next就是一个个盒子我们把盒子里的东西依次拿出来，没有东西了就结束，迭代器只能按顺序从头到尾，并且附有惰性只能一取去一个）
      他的大体结构为 “for 循环变量 in 可迭代对象 [循环代码]”
      在循环变量中默认只读，不能在循环中修改，for先将in右边的内容生成迭代器，然后自动调用.next(返回some 把值交给左边的循环变量并执行打括号里的内容、返回none 没有数据，循环直接跳出)
      然后反复执行调用.next()
      先看in的右侧，是val我们将把值传输进来，然后运行.trim()删除空格以防影响传唤，.chars()是把一串文字，拆成单个字符迭代器
      再看左边, ch是一个变量在每一轮循环当中存放抓取到的单个字符，char规定只能存放当文字符号 */
        if !ch.is_ascii_digit() {
            return Err("错误：包含非数字字符");
        /*if条件判断，if后跟条件表达式，当满足条件后才回去运行花括号里的代码
          如果ch也就是当前循环中拿到的单个字符启用is_ascii_digit()方法进行判断 判断是否为0~9的数字，如果是的话返回true真，不是则返回false
          再用！取反 也就说当ch为7时，结果为真取反直接跳出if语句 */
        }
        let digit= match ch.to_digit(10){
            /*match是Rust专门处理强力分支匹配语法，专门处理Option Result这类只有两种结果的枚举，强制把【成功 失败】两种结果做处理
            match是这样运行的，match 待匹配的值 【情况1 => 执行】 【情况2 => 执行】 
            他与 unwrap的区别是 unwrop是强行拆包，假定一定是Some如果为None则直接程序崩溃，match失败时自定逻辑程序不会崩溃 */
            Some(num) => num,
            /*当判断成功时，我们进行some 先把值取给num */
            None => return Err("错误：无法转换为数字"),
        };
        /*在定义一个digit变量，to表示把当前的东西转化成另一种，就比如说把ch抓取的值给到digital，并启用radix，他会把字符转换成对应的数字的进制
          注意当to_dight返回值时，不是直接返回数字的而是返回Option<u32>  他是rust的枚举(提前规划好的几种固定可选值，只能选一个)
          option在rust中只有两种情况 ,some(值)  none无，他先把some里的值取出来在返回到digit得到最后的值
          为什么to_digit不返回数字而是先返回option在返回值，是因为rust的语言特点 */
        result = result * 10 + digit;
        /*他的功能是将才散的当字符完整的拼成一个整数，假如输入字符串“123“第一个字符就是 0*10+1=1 依此类推，digit就是抓取的单个数字*/
    }
    Ok(result)//他就是这个函数的返回值，整体程序跑完最后的结果就是函数的值
}

fn main(){
    let s1: &str = "12345";
    /*s1是一个变量名，这个变量是一个str，指向了一个“12345”的内存块，所以parse_int(val)这个函数的第一个参数是val ，这个val也是一个名字
      parse_int(s1)的时候，在进入fn parse_int(val)这个函数之后，val就是s1的别名，可以说val就是一个展位符，当parse_int被调用的时候s1就是val */
    match parse_int(s1) {
        Ok(num) => println!("解析成功: {}", num),
        Err(err) => println!("解析失败: {}", err),
    }
    let s2: &str = " 978 ";
    match parse_int(s2) {
        Ok(num) => println!("解析成功: {}", num),
        Err(err) => println!("解析失败: {}", err),
    }
    let s3: &str = "12a34";
    match parse_int(s3) {
        Ok(num) => println!("解析成功: {}", num),
        Err(err) => println!("解析失败: {}", err),
    }
/*match是返回Result的枚举，必须用 match 拆开OK\Err */
}