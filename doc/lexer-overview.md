5. 词法分析器总体流程

词法分析器可看作带向前看（peek）的多分支有限自动机。总调度为 Lexer::next_token（每次产出一个 Token 或 EOF）；Lexer::tokenize 循环调用直至 EOF。注释跳过后递归再次 next_token，不维护显式回退栈。

单次 next_token 分派顺序（src/lexer/lexer.rs）：

1. 跳过空白（skip_whitespace）：空格、Tab、\n、\r、\f、\v，不产出 Token；换行不单独成 Token。

2. 文件末尾：产出 EOF。

3. 注释：// 走 skip_line_comment，/* */ 走 skip_block_comment，不产出 Token，再调 next_token。//、/* 优先于除号识别。

4. 预处理：不单独分派；# 仅作 Hash 界符，#include 等拆成普通 Token。

5. 字符/字符串：'、" 或 L/U/u（及 u8）前缀 → scan_char_literal / scan_string_literal → CharLit / StringLit。

6. 标识符/关键字：字母或 _ 起 → scan_ident → 查表得关键字或 Ident。

7. 数字：0 或 1–9 起 → scan_number（十/八/十六/二进制、浮点、后缀）→ IntLit / FloatLit。

8. 运算符/界符：match 最长匹配（含 ...、->、<<= 等）；/ 仅剩 /、/=。

9. 其它字符：返回 LexerError::Tokenize，不产出未知 Token。
