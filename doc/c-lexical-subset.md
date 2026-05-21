2.2 选取的 C 语言词法子集

本文档描述 lexer-rs 项目实际实现并用于测试覆盖的 C 语言词法子集。实现代码位于 src/lexer/lexer.rs、src/lexer/token.rs；分类约定见 README.md 与 TokenType::category_id。

总体定位：面向课程词法分析实验，以 C23 关键字表与常见常量、运算符为主。README.md 明确不解析预处理。字符 # 仅作为标点 token（Hash）输出，不按预处理指令行处理。

Token 分类编号

category_id 0：EOF、词法错误等
category_id 1：关键字
category_id 2：标识符
category_id 3：常量（整型、浮点、字符、字符串字面量）
category_id 4：运算符
category_id 5：分隔符与标点

1. 标识符与关键字

1.1 标识符

- 形态：[A-Za-z_][A-Za-z0-9_]*
- 仅支持 ASCII 字母、数字与下划线；不支持通用字符名（UCN）及 UTF-8 标识符
- 与关键字表互斥，关键字优先匹配

1.2 标准风格关键字（32 个）

auto、break、case、char、const、continue、default、do、double、else、enum、extern、float、for、goto、if、int、long、register、return、short、signed、sizeof、static、struct、switch、typedef、union、unsigned、void、volatile、while

1.3 扩展关键字

课程模板中的扩展：inline、restrict、bool、_Bool、_Complex、_Imaginary、_Generic

C23 增补（本项目额外支持）：

下划线形式：_Alignas、_Alignof、_Atomic、_BitInt、_Decimal128、_Decimal32、_Decimal64、_Noreturn、_Static_assert、_Thread_local

无下划线或新式拼写：alignas、alignof、constexpr、false、nullptr、static_assert、thread_local、true、typeof、typeof_unqual

1.4 未纳入

- 未列入上述表的关键字（例如 asm）—— 不实现
- 非 C 运算符序列 :: —— 遇则报词法错误

2. 常量和字面量

2.1 整数字面量

- 十进制整数（以 1…9 开头；支持数字分隔符 '，如 1'000'000）
- 八进制整数（以 0 开头，仅含 0–7；含 8、9 报错）
- 十六进制整数（前缀 0x 或 0X）
- 二进制整数（前缀 0b 或 0B，C23 常见扩展）
- 整型后缀：u、U、l、L 及其连续组合（如 UL、ull），匹配规则较宽松

2.2 浮点字面量

- 十进制浮点：如 3.14、.5、1e10、2.5E-3
- 十六进制浮点：如 0x1.8p+1、0X1.fp-4（须含 p 或 P 指数）
- 浮点后缀：f、F、l、L；以及 C23 十进制浮点后缀 df、dd、dl
- 未实现：虚数常量后缀 i、I（仅有 _Imaginary 关键字，无数值虚部后缀）

2.3 字符字面量

- 普通字符：如 'a'
- 带前缀：L'a'、u'a'、U'a'、u8'A'
- 转义序列：\n、\t、\\、\'、\"、\?、八进制 \0–\7、\x 十六进制、\u（4 位）、\U（8 位）

2.4 字符串字面量

- 普通字符串：如 "hello"
- 带前缀：L"abc"、u"abc"、U"abc"、u8"abc"
- 支持与字符字面量相同的转义序列
- 相邻字符串字面量（如 "a" "b"）产出两个 StringLit token，不在词法阶段拼接

2.5 字面量限制

- 字符常量与字符串中不支持反斜杠续行（行末 \ 接换行）；未转义换行报词法错误
- 不按宽字符多字符常量等语义细分，仅扫描至配对引号并归类为 CharLit 或 StringLit

3. 运算符与界符

3.1 单字符运算符与界符

( ) [ ] { } , . ; : ? + - * / % & | ^ ~ ! = < >

3.2 多字符运算符与界符

-> ++ -- << >> <= >= == != && || += -= *= /= %= &= |= ^= <<= >>= ...

3.3 标点

- #：作为 Hash token，不作预处理指令语义处理
- *、& 在词法层统一为运算符，不区分间接/取址等语法角色

4. 注释与空白符

4.1 空白符

- 凡满足 ASCII 空白（is_ascii_whitespace）的字符：空格、Tab、换行 \n、回车 \r、换页 \f、垂直制表 \v
- 空白符全部跳过，不产出 token

4.2 换行符

- \n 作为空白处理；不单独作为换行 token 输出

4.3 注释

- 单行注释：// ...（至行尾或文件尾）
- 块注释：/* ... */（未闭合则报词法错误）


1. 预处理器指令

本项目不选取预处理词法子集。

源文件中的 #include、#define 等，词法上仅表现为 Hash 及后续普通 token 序列，不进行宏展开或条件编译处理。

