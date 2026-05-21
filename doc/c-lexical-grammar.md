lexer-rs 词法子集正规文法

本文档给出与 doc/c-lexical-subset.md 一致的词法正规文法，对应实现 src/lexer/lexer.rs。记号：反引号内为产生式；`|` 择一；`*` 零次或多次；`+` 一次或多次；`?` 可选；`ε` 空前缀。

3.1 基本字符类

设：

- `letter -> A|B|...|Z|a|b|...|z`
- `digit -> 0|1|2|3|4|5|6|7|8|9`
- `nz_digit -> 1|2|3|4|5|6|7|8|9`
- `oct_digit -> 0|1|2|3|4|5|6|7`
- `bin_digit -> 0|1`
- `hex_digit -> digit|a|b|c|d|e|f|A|B|C|D|E|F`
- `id_start -> letter|_`
- `id_char -> letter|digit|_`
- `digit_sep -> '`
- `ws -> ' '|'\t'|'\r'|'\f'|'\v'`
- `newline -> '\n'`
- `escape_simple -> n|t|r|v|b|f|a|\\|'|\"|?`

为书写数字字面量，另设（允许数字分隔符 `'`）：

- `dec_digits -> digit (digit_sep? digit)*`
- `hex_digits -> hex_digit (digit_sep? hex_digit)*`
- `oct_digits -> oct_digit (digit_sep? oct_digit)*`
- `bin_digits -> bin_digit (digit_sep? bin_digit)*`

3.2 标识符与关键字的正规定义

- `identifier -> id_start id_char*`

- `keyword -> kw_std | kw_ext | kw_c23`

- `kw_std -> auto|break|case|char|const|continue|default|do|double|else|enum|extern|float|for|goto|if|int|long|register|return|short|signed|sizeof|static|struct|switch|typedef|union|unsigned|void|volatile|while`

- `kw_ext -> inline|restrict|bool|_Bool|_Complex|_Imaginary|_Generic`

- `kw_c23 -> _Alignas|_Alignof|_Atomic|_BitInt|_Decimal128|_Decimal32|_Decimal64|_Noreturn|_Static_assert|_Thread_local|alignas|alignof|constexpr|false|nullptr|static_assert|thread_local|true|typeof|typeof_unqual`

3.3 数字字面量的正规定义

1. 十进制整数

- `dec_int -> nz_digit dec_digits?`
- `zero_int -> 0`

2. 八进制整数

- `oct_int -> 0 oct_digits+`

3. 十六进制整数

- `hex_int -> 0(x|X) hex_digits+`

1. 二进制整数

- `bin_int -> 0(b|B) bin_digits+`

5. 整型后缀

- `int_suffix -> (u|U|l|L)*`
- `integer -> (dec_int | zero_int | oct_int | hex_int | bin_int) int_suffix?`

6. 十进制浮点数

- `dec_frac -> dec_digits '.' dec_digits? | '.' dec_digits`
- `dec_exp -> (e|E) (+|-)? dec_digits`
- `dec_float -> dec_frac dec_exp? | dec_digits dec_exp`

7. 十六进制浮点数

- `hex_frac -> hex_digits '.' hex_digits? | '.' hex_digits | hex_digits`
- `hex_exp -> (p|P) (+|-)? dec_digits`
- `hex_float -> 0(x|X) hex_frac hex_exp`

8. 浮点后缀

- `float_suffix -> df|dd|dl|f|F|l|L`
- `float -> (dec_float | hex_float) float_suffix?`

说明：亦支持以 `.` 开头的十进制浮点（归入 `dec_frac` 第二分支）；`0` 后接 `.` 或 `e`/`E` 时按十进制浮点扫描。不实现虚数后缀 `i`、`I`。

9. 总体数字

- `number -> hex_float | hex_int | bin_int | float | oct_int | dec_int | zero_int`

实现约束（扫描时判错，非产生式）：

- `0` 后若出现 `8`、`9` 且不构成 `0x`、`0b`、`.`、`e`/`E` 等合法后续，则拒绝；
- 八进制段内出现 `8`、`9` 拒绝。

3.4 字符字面量与字符串字面量的正规定义

1. 前缀

- `char_prefix -> ε | L | u | U | u8`
- `str_prefix -> ε | L | u | U | u8`

2. 转义序列

- `oct_escape -> \ oct_digit oct_digit? oct_digit?`
- `hex_escape -> \x hex_digit+`
- `uni_escape4 -> \u hex_digit hex_digit hex_digit hex_digit`
- `uni_escape8 -> \U hex_digit hex_digit hex_digit hex_digit hex_digit hex_digit hex_digit hex_digit`
- `escape -> \ escape_simple | oct_escape | hex_escape | uni_escape4 | uni_escape8`

说明：本项目不支持 `escape` 中的反斜杠续行（`\` 后接换行拼接到下一物理行）。

3. 字符字面量

- `char_body -> (除 '、\、换行以外的任意单字符) | escape`
- `char_literal -> char_prefix ' char_body+ '`

4. 字符串字面量

- `str_body -> ((除 "、\、换行以外的任意字符) | escape)*`
- `string_literal -> str_prefix " str_body "`

说明：相邻 `string_literal` 不合并，各产出独立 token。

3.5 注释与预处理器的正规定义

1. 单行注释

- `line_comment -> // [^\n]*`

2. 块注释

- `block_comment -> /* block_body */`
- `block_body -> ([^*] | *+[^*/])* *+ /`

（与常见写法 `block_comment -> /\*([^*]|\*+[^*/])*\*+/` 等价。）

3. 空白与跳过

- `blank -> ws | newline`
- `skip -> blank | line_comment | block_comment`

说明：空白与注释不产出 token，由词法扫描器在识别 `lexeme` 前反复消费 `skip`。

4. 预处理逻辑行（课程模板，本项目未实现）

课程参考形式：

- `pp_line -> # ([^\n\\] | \\\n)*`

含义：以 `#` 开头，后续为预处理逻辑行内容，允许 `\` 与换行构成续行。

本项目约定：不解析预处理。`#` 仅作为界符 `punctuator` 中的 `#` 输出 Hash token；`#include`、`#define` 等按普通 `lexeme` 序列切分，无 `pp_line` 识别与宏展开。

3.6 运算符与界符的正规定义

运算符与界符为有限集合，采用有限并直接列出。识别时按最长匹配优先（例如 `<<=` 先于 `<`）。

1. 界符（分隔符与标点，category_id 5）

- `punctuator -> ( | ) | [ | ] | { | } | , | . | ; | : | ? | #`

说明：`#` 在本项目中记为 Hash，不按预处理指令处理。

2. 运算符（category_id 4）

- `operator -> + | - | * | / | % | & | | | ^ | ~ | ! | = | < | > | -> | ++ | -- | << | >> | <= | >= | == | != | && | || | += | -= | *= | /= | %= | &= | |= | ^= | <<= | >>= | ...`

说明：`*`、`&` 在词法层统一为 `operator`，不区分取址、间接等语法角色；`::` 不在 `operator` 中，遇则报错。

3.7 源文件词法结构（总控）

- `lexeme -> keyword | identifier | number | char_literal | string_literal | operator | punctuator`
- `source -> skip* (lexeme skip*)* EOF`

识别策略为：

1. 反复跳过 `skip`；
2. 在下一输入位置对 `number` 做 `0` 分支判断（`0x`/`0X`、`0b`/`0B`、八进制、`.`、`e`/`E`、单独 `0` 等）；
3. 对 `L'`、`L"`、`u'`、`u"`、`U'`、`U"`、`u8'`、`u8"` 进入 3.4 带前缀字面量；
4. 对其余符号按 3.6 最长匹配得到 `operator` 或 `punctuator`；
5. 字母或 `_` 起头则走 3.2。
