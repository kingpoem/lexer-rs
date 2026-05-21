7. 实验结论与常见问题

7.1 实验结论

功能结论

- 对实验用 C 子集，词法分析结果与手工构造的 Token 序列一致；批量脚本可对全部 .c 用例生成 .token 文件。
- 输出格式为（category_id, 'lexeme'）或（category_id, TokenType）当无原文片段（如 EOF）。category_id：1 关键字、2 标识符、3 常量、4 运算符、5 界符、0 EOF。
- 关键字与标识符采用“先最大匹配读入，再查表”策略，拼写为 int 等保留字时不会误判为 Ident。

算法结论

- 单指针从左到右扫描，时间复杂度 O(n)，n 为源文件字节数。
- 运算符按最长匹配识别（如 <<= 不会拆成 < 与 <=）。
- 结构上等价于多个子有限自动机由 next_token 分派，见 doc/lexer-dfa.md、doc/lexer-algorithm.md。

测试结论

- cargo test 覆盖关键字、运算符、数字、注释、简单程序及错误路径。
- make test 或 bash scripts/01-test-all.sh 可对 test/c-program 逐文件跑词法并检查是否成功写 token。

7.2 可能出现的问题与解决方法

问题：运行 cargo run 提示找不到输入文件

原因：未传源文件路径，或路径相对当前工作目录不正确。

解决：在项目根目录执行，例如 cargo run -- test/c-program/01-basic_declare_assign.c；确认 .c 文件存在。

问题：输出 token 文件在哪里

原因：默认写入 test/token/，文件名由源文件 stem 加 .token 后缀。

解决：查看终端提示“已输出: …”；可用 -o 或 --target 指定输出路径，扩展名须为 .token。

问题：与任务书示例（2, 'main'）格式不一致

原因：本项目用 category_id 数字编号，任务书示例中 2 表示标识符，与 README 约定一致，但括号与引号样式可能不同。

解决：在报告中说明分类表（见 README、doc/c-lexical-subset.md）；若教师要求严格同款括号，可在 Token 的 Display 实现中调整格式，不改变 category_id 语义。

问题：含 #include 的源程序 token 很多且含 Hash

原因：未做预处理，# 被切成 Hash 与后续标识符等。

解决：实验若只要求词法阶段，在报告中写明“不展开宏”；若必须用预处理后的源，需先用 gcc -E 生成 .i 再交给本词法器，并说明与课堂“预处理行”实验点的差异。

问题：08、09 或 0x 写法报错

原因：本实现对前导 0 的八进制较严格，0 后直接 8/9 拒绝；0x 需合法十六进制位。

解决：改用 0x 表示十六进制；八进制勿写 08；查阅错误信息中的行列号定位源文件位置。

问题：字符串换行导致词法错误

原因：不支持 \" 行末反斜杠续行。

解决：将字符串写在一行内，或使用 \n 转义；不要用 C 预处理式续行。

问题：:: 或未知字符 @ 报错

原因：C++ 作用域解析 :: 不在 C 词法子集；@ 非 C 词法字符。

解决：检查是否误用 C++ 语法；删除非法字符。

问题：块注释未闭合

原因：/* 后缺少 */

解决：补全 */；错误信息含“未结束”类提示。

问题：关键字拼写正确却识别为 Ident

原因：拼写不在关键字表（如 asm）；或大小写不一致（关键字区分大小写）。

解决：对照 doc/c-lexical-subset.md 关键字列表；C 关键字均为小写（_Bool 等除外）。

问题：make test 或脚本失败

原因：cargo 未安装、编译错误、某一 .c 触发词法错误。

解决：先 cargo build；单独 cargo run -- <失败的.c> 看报错；cargo test 定位单元测试失败。

问题：token 数量比预期多

原因：注释已跳过不应产出 token；若仍偏多，可能是 #、字符串、字符字面量按多个 token 或长 lexeme 正常切分。

解决：对照 .token 逐行看 category_id；#include 会产生 Hash、include、< 等连续 token，属预期行为。

问题：实验报告要求贴 DFA 或正规文法

解决：直接引用 doc/lexer-dfa.md、c-lexical-grammar.md、c-lexical-subset.md；流程说明用 doc/lexer-overview.md。
