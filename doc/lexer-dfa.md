lexer-rs 词法分析状态转换图（DFA）

说明：下图均为有限状态的方向图。圆圈结点表示状态；带标记符号的有向边表示在该状态下读入边标符号时发生状态迁移（未标出的“其它符号”可在文中单独说明）。初态用 `[*]` 指向；终态用双圆圈结点（Mermaid 中 `<<accept>>`）表示成功识别并输出 token 或结束扫描。实现见 `src/lexer/lexer.rs`。

图 1 单次取词总控（next_token）

对应 `next_token`：先跳过空白，再根据当前首字符进入各子自动机或单字符终态。注释识别后不输出 token，回到初态继续读入（图中以回到 q0 表示）。

```mermaid
stateDiagram-v2
    direction LR

    [*] --> q0

    q0 --> q0 : "空白符"
    q0 --> q_eof : "EOF"
    q_eof --> [*]

    q0 --> q_slash : "/"
    q_slash --> q0 : "第二个 /"
    q_slash --> q_blk : "*"
    q_slash --> q_tok : "="
    q_slash --> q_tok : "其它"
    q_blk --> q0 : "*/ 结束"

    q0 --> q_id : "letter 或 _"
    q0 --> q_num : "0 或 nz_digit"
    q0 --> q_lit : "' 或 \" 或 L U u"

    q0 --> q_tok : "()[]{};,~?#"
    q0 --> q_dot : "."
    q0 --> q_colon : ":"
    q0 --> q_plus : "+"
    q0 --> q_minus : "-"
    q0 --> q_star : "*"
    q0 --> q_pct : "%"
    q0 --> q_amp : "&"
    q0 --> q_bar : "|"
    q0 --> q_caret : "^"
    q0 --> q_bang : "!"
    q0 --> q_eq : "="
    q0 --> q_lt : "<"
    q0 --> q_gt : ">"

    q_dot --> q_tok : "单点结束"
    q_dot --> q_num : ".digit"
    q_dot --> q_tok : "第三个 . 为 ..."

    q_colon --> q_err : "第二个 :"
    q_colon --> q_tok : "非 :"

    q_plus --> q_tok : "+ ++ +="
    q_minus --> q_tok : "- -> -- -="
    q_star --> q_tok : "* *="
    q_pct --> q_tok : "% %="
    q_amp --> q_tok : "& && &="
    q_bar --> q_tok : "| || |="
    q_caret --> q_tok : "^ ^="
    q_bang --> q_tok : "! !="
    q_eq --> q_tok : "= =="
    q_lt --> q_tok : "< << <= <<="
    q_gt --> q_tok : "> >> >= >>="

    q_id --> q_tok : "图2"
    q_num --> q_tok : "图3"
    q_lit --> q_tok : "图4"

    q0 --> q_err : "其它"

    state q_eof <<accept>>
    state q_tok <<accept>>
```

图 2 标识符 / 关键字（scan_ident）

初态已读入 `id_start`。终态根据关键字表查表输出 keyword 或 identifier。

```mermaid
stateDiagram-v2
    direction LR

    [*] --> qI1

    qI1 --> qI1 : "letter digit _"
    qI1 --> qI_end : "其它符号"

    qI_end --> q_kw : 命中 keyword 表
    qI_end --> q_id : 未命中

    state q_kw <<accept>>
    state q_id <<accept>>
```

图 3 数字字面量（scan_number，以首字符 0 与非 0 分支）

边标 `digit` 表示 0–9；`hex` 表示十六进制位；`oct` 表示 0–7；`bin` 表示 0–1；`' ` 表示数字分隔符撇号（非引号字面量）。

```mermaid
stateDiagram-v2
    direction LR

    [*] --> qN_entry

    qN_entry --> qN_zero : 0
    qN_entry --> qN_dec : nz_digit

    qN_dec --> qN_dec : "digit 或 '"
    qN_dec --> qN_dec_f : "."
    qN_dec --> qN_dec_e : "e E"
    qN_dec --> qN_suf_i : "u U l L"
    qN_dec --> qN_int : "其它"

    qN_dec_f --> qN_dec_f : "digit 或 '"
    qN_dec_f --> qN_dec_e : "e E"
    qN_dec_f --> qN_suf_f : "f F l L df dd dl"
    qN_dec_f --> qN_float : "其它"

    qN_dec_e --> qN_dec_e : "+ - digit '"
    qN_dec_e --> qN_suf_f : "浮点后缀"
    qN_dec_e --> qN_float : "其它"

    qN_zero --> qN_hex : "x X"
    qN_zero --> qN_bin : "b B"
    qN_zero --> qN_dec_f : "."
    qN_zero --> qN_dec_e : "e E"
    qN_zero --> qN_oct : "oct 1-7"
    qN_zero --> qN_int : "后缀或结束"
    qN_zero --> qN_err : "8 9"

    qN_hex --> qN_hex : "hex 或 '"
    qN_hex --> qN_hex_f : "."
    qN_hex --> qN_hex_p : "p P"
    qN_hex --> qN_suf_i : "整型结束"
    qN_hex --> qN_int : "其它"

    qN_hex_f --> qN_hex_f : "hex 或 '"
    qN_hex_f --> qN_hex_p : "p P"
    qN_hex_f --> qN_err : "无 p"

    qN_hex_p --> qN_hex_p : "指数部"
    qN_hex_p --> qN_suf_f : "浮点后缀"
    qN_hex_p --> qN_float : "其它"

    qN_oct --> qN_oct : "oct 或 '"
    qN_oct --> qN_err : "8 9"
    qN_oct --> qN_suf_i : "后缀"
    qN_oct --> qN_int : "其它"

    qN_bin --> qN_bin : "bin 或 '"
    qN_bin --> qN_err : "无 bin 位"
    qN_bin --> qN_suf_i : "后缀"
    qN_bin --> qN_int : "其它"

    qN_suf_i --> qN_suf_i : "u U l L"
    qN_suf_i --> qN_int : "其它"
    qN_suf_f --> qN_suf_f : "浮点后缀"
    qN_suf_f --> qN_float : "其它"

    state qN_int <<accept>>
    state qN_float <<accept>>
    state qN_err <<reject>>
```

图 4 字符与字符串字面量（scan_char_literal / scan_string_literal）

`qL0` 为读前缀后的状态；`qL_open` 已读左引号；`qL_esc` 读到反斜杠后的转义处理。

```mermaid
stateDiagram-v2
    direction LR

    [*] --> qL0

    qL0 --> qL0 : "u 待 8"
    qL0 --> qL_open : "前缀或引号"

    qL_open --> qL_body : "普通字符"
    qL_open --> qL_esc : "\\"
    qL_open --> qL_err : "换行"
    qL_open --> qL_close : "闭引号"

    qL_body --> qL_body : "普通字符"
    qL_body --> qL_esc : "\\"
    qL_body --> qL_err : "换行"
    qL_body --> qL_close : "闭引号"

    qL_esc --> qL_body : "简单转义"
    qL_esc --> qL_body : "八进制"
    qL_esc --> qL_body : "x hex"
    qL_esc --> qL_body : "u 四位"
    qL_esc --> qL_body : "U 八位"
    qL_esc --> qL_err : "非法或 EOF"

    qL_close --> qL_char : 字符字面量终态
    qL_close --> qL_str : 字符串字面量终态

    state qL_char <<accept>>
    state qL_str <<accept>>
    state qL_err <<reject>>
```

图 5 块注释（skip_block_comment）

```mermaid
stateDiagram-v2
    direction LR

    [*] --> qC1

    note right of qC1
        入口已消费 /*
    end note

    qC1 --> qC1 : "非 *"
    qC1 --> qC_star : "*"

    qC_star --> qC_end : "/"
    qC_star --> qC_star : "*"
    qC_star --> qC1 : "其它"

    qC1 --> qC_err : "EOF"
    qC_star --> qC_err : "EOF"

    qC_end --> [*]

    state qC_end <<accept>>
    state qC_err <<reject>>
```

图 6 整文件 tokenize 循环

外层 `tokenize` 反复调用 `next_token` 直至 EOF 终态。

```mermaid
stateDiagram-v2
    direction TB

    [*] --> qT0

    qT0 --> qT_next : 调用 next_token
    qT_next --> qT0 : "非 EOF"
    qT_next --> qT_done : "EOF"

    qT_done --> [*]

    state qT_done <<accept>>
```

符号约定（边标缩写）

- letter：A–Z、a–z
- nz_digit：1–9
- 空白符：空格、Tab、\\n、\\r、\\f、\\v
- 其它符号：不在当前状态出边集合中的输入，由实现结束当前 lexeme 或进入 q_err

与 doc/c-lexical-grammar.md 关系：各子图对应 3.2–3.5 节文法；总控图 1 对应 3.7 节 `source -> skip* (lexeme skip*)* EOF`。

文档版本：与 lexer-rs 源码同步维护。
