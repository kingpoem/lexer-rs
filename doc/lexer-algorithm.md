6. 核心算法与时间复杂度

记 n 为源程序字节长度，m 为当前词素（lexeme）长度。lexer-rs 用单指针模拟有限自动机，未生成显式转移表；编译原理上属于单遍扫描、无回溯（除注释后重新取词）的词法分析。

6.1 单遍扫描与总调度（next_token）

词法分析经典模型：从左到右读入，读指针只增不减，每个输入字符被处理 O(1) 次。`tokenize` 仅循环调用 `next_token` 直至 EOF；核心在 `next_token`：跳过空白 → 判 EOF → 按当前字符分派到子自动机。

以下摘自 `src/lexer/lexer.rs`（`next_token` 入口与注释分派），并加说明性注释：

```rust
pub fn next_token(&mut self) -> Result<Token, LexerError> {
    // 初态等价操作：消费连续空白，不产出 token（对应 DFA 的 skip 边）
    self.skip_whitespace();

    // 若指针已到源程序末尾，进入终态，产出 EOF
    if self.is_at_end() {
        let p = self.mark_here(0);
        return Ok(Token::simple(TokenType::Eof, p));
    }

    // 读当前输入符号，作为总调度上的“当前状态输入”
    let b = self.cur_byte().unwrap();

    // 向前看 1 个字符：区分 // 单行注释与除号 /
    // 注释子自动机跑完后不返回 token，递归调用自身，相当于回到初态
    if b == b'/' && self.peek(1) == Some(b'/') {
        self.skip_line_comment();
        return self.next_token();
    }
    // 向前看：区分 /* 块注释
    if b == b'/' && self.peek(1) == Some(b'*') {
        self.skip_block_comment()?;
        return self.next_token();
    }

    // 此后还有：L'/L"/u8" 等字面量前缀判断、match 运算符/界符、
    // scan_number、scan_ident 等子自动机入口（见源码 56–174 行）
    // ...
}
```

注释不产出 token，消费后递归 `next_token`，等价于初态重入；总时间仍为 O(n)。`peek(k)` 为对有限自动机的有界向前看，k ≤ 2，与「最长匹配」配合，不构成对输入的回溯扫描。

复杂度：整文件 O(n)；`skip_whitespace`、单行/块注释均为沿输入线性前进，O(段长)，计入 n。

6.2 运算符与界符的最长匹配

对 `+`、`<<=`、`...` 等，在 `match` 中按长度优先分支（先判三字符再二字符再单字符），实现编译器教材中的「最长匹配（maximal munch）」规则，避免将 `<<=` 拆成 `<` 与 `<=`。

以下摘自 `src/lexer/lexer.rs`（`match b` 片段），并加说明性注释：

```rust
match b {
    // 例：'.' 的三种可能，按长度从长到短判定（最长匹配）
    b'.' if self.peek(1) == Some(b'.') && self.peek(2) == Some(b'.') => {
        // 读入 "..."，产出 Ellipsis，共 3 字符，O(1)
        // advance × 3 后 emit_text(...)
    }
    b'.' if self.peek(1).is_some_and(|x| x.is_ascii_digit()) => {
        // ".5" 形式，交给十进制浮点子自动机
        self.scan_float_leading_dot()
    }
    b'.' => Ok(self.eat_one(TokenType::Dot)), // 仅剩单字符 '.'

    // 例：'<' 先判 <<=，再 <<，再 <=，最后 <
    b'<' if self.peek(1) == Some(b'<') && self.peek(2) == Some(b'=') => {
        Ok(self.eat_n(3, TokenType::ShlAssign)) // "<<="
    }
    b'<' if self.peek(1) == Some(b'<') => Ok(self.eat_n(2, TokenType::Shl)),
    b'<' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::Le)),
    b'<' => Ok(self.eat_one(TokenType::Lt)),

    // 单字符界符：读 1 次即终态
    b'(' => Ok(self.eat_one(TokenType::LParen)),
    // ...
}
```

单 token 消耗字符数有常数上界（≤3），单次 O(1)；全体运算符识别摊还进 O(n)。

6.3 标识符的最大匹配与关键字分类

标识符子自动机：从 `id_start` 贪婪读 `id_char*`，至第一个非法字符停止；再查保留字表区分 keyword / Ident。

以下摘自 `src/lexer/lexer.rs`（`scan_ident`）：

```rust
fn scan_ident(&mut self) -> Result<Token, LexerError> {
    // 记录 lexeme 起始位置与行列号，供 TokenPos 使用
    let s = self.pos;
    let l = self.line;
    let c = self.column;

    // 标识符自动机“接受前”循环：处于“读 id_char”状态
    while let Some(b) = self.cur_byte() {
        if b.is_ascii_alphanumeric() || b == b'_' {
            self.advance(); // 消费一个 id_char，留在同一逻辑状态
        } else {
            break; // 遇分隔符/运算符等，停止（不消费该字符，留给下次 next_token）
        }
    }

    // 子串 [s..pos) 即为最长匹配的标识符拼写
    let text = &self.source[s..self.pos];

    // 保留字分类：查表成功 → 关键字 token，否则 → 普通标识符
    let kind = keyword_from_spelling(text).unwrap_or(TokenType::Ident);

    self.emit_text(kind, s, l, c) // 构造 Token 并拷贝原文 text
}
```

关键字查表（`src/lexer/token.rs`）：

```rust
pub fn keyword_from_spelling(s: &str) -> Option<TokenType> {
    // strum：将字符串与枚举变体名匹配（如 "int" → TokenType::Int）
    s.parse::<TokenType>().ok()
        // 过滤：仅保留 is_keyword() 为真的变体，避免把 "Plus" 等运算符名误判
        .filter(|k| k.is_keyword())
}
```

复杂度：扫描 O(m)；查表 O(K·m)，K 为关键字个数常数，记 O(m)。

6.4 数字字面量的多分支自动机

`scan_number` 根据首字符与向前看，进入不同数字子自动机，无回退。

以下摘自 `src/lexer/lexer.rs`（`scan_number` 分支头）：

```rust
fn scan_number(&mut self) -> Result<Token, LexerError> {
    if self.cur_byte() == Some(b'0') {
        // 分支 1：0x / 0X → 十六进制整数或十六进制浮点（含 p 指数）
        if matches!(self.peek(1), Some(b'x' | b'X')) {
            return self.scan_hex_number();
        }
        // 分支 2：0b / 0B → 二进制整数
        if matches!(self.peek(1), Some(b'b' | b'B')) {
            return self.scan_binary_int();
        }
        // 分支 3：0. / 0e → 十进制浮点
        if self.peek(1) == Some(b'.') {
            return self.scan_dec_float();
        }
        if matches!(self.peek(1), Some(b'e' | b'E')) {
            return self.scan_dec_float();
        }
        // 分支 4：08… 八进制；00…；单独 0；非法 8/9 等（见源码 248–275 行）
        // ...
    }
    // 首字符为 1–9：十进制整数或十进制浮点子自动机
    self.scan_dec_int_or_float()
}
```

各子函数内仅为 while 消费 digit、`'` 分隔符、u/l 后缀等，单条 lexeme O(m)。

复杂度：单条字面量 O(m)；全文件 O(n)。

6.5 字符与字符串字面量自动机

`skip_char_body` 在开引号后运行：普通字符前进；`\` 进入转义子状态；遇闭引号 `delim` 成功；遇未转义换行报错。

以下摘自 `src/lexer/lexer.rs`（`skip_char_body` 核心结构）：

```rust
fn skip_char_body(&mut self, delim: u8, is_string: bool) -> Result<(), LexerError> {
    // delim 为 '\'' 或 '\"'，区分字符常量与字符串常量
    while let Some(b) = self.cur_byte() {
        if b == b'\\' {
            // 进入转义子自动机：先消费 '\'
            self.advance();
            if self.is_at_end() {
                return Err(/* 文件在 \ 后结束 */);
            }
            let e = self.cur_byte().unwrap(); // 转义引导后的第一个字符

            if e == b'x' {
                // \xHH… 十六进制转义，至少 1 位 hex
                self.advance();
                // 校验并消费连续 hex_digit
                // ...
                continue; // 回到 body 状态，继续读直到 delim
            }
            if e == b'u' {
                // \uXXXX 固定 4 位十六进制
                self.advance();
                for _ in 0..4 { /* 读 4 个 hex，否则报错 */ }
                continue;
            }
            if e == b'U' {
                // \UXXXXXXXX 固定 8 位十六进制
                self.advance();
                for _ in 0..8 { /* 读 8 个 hex */ }
                continue;
            }
            if matches!(e, b'0'..=b'7') {
                // 八进制 \0–\7，最多再读 2 位八进制数字
                self.advance();
                // while k < 3 && 下一位是 0–7 ...
                continue;
            }
            // 单字符转义：\n \t \\ \' \" 等，消费 e 后 continue
            self.advance();
            continue;
        }

        if b == delim {
            // 读到闭引号，body 结束（调用方再 advance 掉引号）
            return Ok(());
        }
        if b == b'\n' {
            // 本项目不支持续行，未转义换行直接词法错误
            return Err(/* 字符串或字符常量中不允许换行 */);
        }

        // 普通字符：O(1) 前进，仍在 body 状态
        self.advance();
    }
    // while 结束仍未见 delim：缺闭引号
    Err(/* 未结束的字符或字符串 */)
}
```

复杂度：O(m)，m 为引号内扫描的字节数（含转义序列占用的源字符）。
