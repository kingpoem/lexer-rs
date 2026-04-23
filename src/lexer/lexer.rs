use super::token::{Token, TokenPos, TokenType, keyword_from_spelling};
use crate::utils::errors::LexerError;

pub struct Lexer {
    source: String,
    bytes: Vec<u8>,
    pos: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: String) -> Self {
        let bytes = source.as_bytes().to_vec();
        Self {
            source,
            bytes,
            pos: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut v = Vec::new();
        loop {
            let t = self.next_token()?;
            let eof = t.is_eof();
            v.push(t);
            if eof {
                break;
            }
        }
        Ok(v)
    }

    pub fn next_token(&mut self) -> Result<Token, LexerError> {
        self.skip_whitespace();

        if self.is_at_end() {
            let p = self.mark_here(0);
            return Ok(Token::simple(TokenType::Eof, p));
        }

        let b = self.cur_byte().unwrap();

        if b == b'/' && self.peek(1) == Some(b'/') {
            self.skip_line_comment();
            return self.next_token();
        }
        if b == b'/' && self.peek(1) == Some(b'*') {
            self.skip_block_comment()?;
            return self.next_token();
        }

        if b == b'L' {
            if self.peek(1) == Some(b'\'') {
                return self.scan_char_literal();
            }
            if self.peek(1) == Some(b'\"') {
                return self.scan_string_literal();
            }
        }
        if b == b'U' {
            if self.peek(1) == Some(b'\'') {
                return self.scan_char_literal();
            }
            if self.peek(1) == Some(b'\"') {
                return self.scan_string_literal();
            }
        }
        if b == b'u' {
            if self.peek(1) == Some(b'8') && self.peek(2) == Some(b'\'') {
                return self.scan_char_literal();
            }
            if self.peek(1) == Some(b'8') && self.peek(2) == Some(b'\"') {
                return self.scan_string_literal();
            }
            if self.peek(1) == Some(b'\'') {
                return self.scan_char_literal();
            }
            if self.peek(1) == Some(b'\"') {
                return self.scan_string_literal();
            }
        }

        if b == b'\'' {
            return self.scan_char_literal();
        }
        if b == b'\"' {
            return self.scan_string_literal();
        }

        match b {
            b'(' => Ok(self.eat_one(TokenType::LParen)),
            b')' => Ok(self.eat_one(TokenType::RParen)),
            b'[' => Ok(self.eat_one(TokenType::LBrack)),
            b']' => Ok(self.eat_one(TokenType::RBrack)),
            b'{' => Ok(self.eat_one(TokenType::LBrace)),
            b'}' => Ok(self.eat_one(TokenType::RBrace)),
            b';' => Ok(self.eat_one(TokenType::Semi)),
            b',' => Ok(self.eat_one(TokenType::Comma)),
            b'~' => Ok(self.eat_one(TokenType::Tilde)),
            b'?' => Ok(self.eat_one(TokenType::QMark)),
            b'#' => Ok(self.eat_one(TokenType::Hash)),

            b':' if self.peek(1) == Some(b':') => Err(self.make_err("C 中不应出现 '::'")),
            b':' => Ok(self.eat_one(TokenType::Colon)),

            b'.' if self.peek(1) == Some(b'.') && self.peek(2) == Some(b'.') => {
                let s = self.pos;
                let l = self.line;
                let c = self.column;
                self.advance();
                self.advance();
                self.advance();
                self.emit_text(TokenType::Ellipsis, s, l, c)
            }
            b'.' if self.peek(1).is_some_and(|x| x.is_ascii_digit()) => self.scan_float_leading_dot(),
            b'.' => Ok(self.eat_one(TokenType::Dot)),

            b'=' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::Eq)),
            b'=' => Ok(self.eat_one(TokenType::Assign)),

            b'+' if self.peek(1) == Some(b'+') => Ok(self.eat_n(2, TokenType::Inc)),
            b'+' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::PlusAssign)),
            b'+' => Ok(self.eat_one(TokenType::Plus)),

            b'-' if self.peek(1) == Some(b'>') => Ok(self.eat_n(2, TokenType::Arrow)),
            b'-' if self.peek(1) == Some(b'-') => Ok(self.eat_n(2, TokenType::Dec)),
            b'-' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::MinusAssign)),
            b'-' => Ok(self.eat_one(TokenType::Minus)),

            b'*' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::StarAssign)),
            b'*' => Ok(self.eat_one(TokenType::Star)),

            b'/' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::SlashAssign)),
            b'/' => Ok(self.eat_one(TokenType::Slash)),

            b'%' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::PercentAssign)),
            b'%' => Ok(self.eat_one(TokenType::Percent)),

            b'&' if self.peek(1) == Some(b'&') => Ok(self.eat_n(2, TokenType::And)),
            b'&' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::AndAssign)),
            b'&' => Ok(self.eat_one(TokenType::BitAnd)),

            b'|' if self.peek(1) == Some(b'|') => Ok(self.eat_n(2, TokenType::Or)),
            b'|' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::OrAssign)),
            b'|' => Ok(self.eat_one(TokenType::BitOr)),

            b'^' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::XorAssign)),
            b'^' => Ok(self.eat_one(TokenType::Xor)),

            b'!' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::Ne)),
            b'!' => Ok(self.eat_one(TokenType::Not)),

            b'<' if self.peek(1) == Some(b'<') && self.peek(2) == Some(b'=') => {
                Ok(self.eat_n(3, TokenType::ShlAssign))
            }
            b'<' if self.peek(1) == Some(b'<') => Ok(self.eat_n(2, TokenType::Shl)),
            b'<' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::Le)),
            b'<' => Ok(self.eat_one(TokenType::Lt)),

            b'>' if self.peek(1) == Some(b'>') && self.peek(2) == Some(b'=') => {
                Ok(self.eat_n(3, TokenType::ShrAssign))
            }
            b'>' if self.peek(1) == Some(b'>') => Ok(self.eat_n(2, TokenType::Shr)),
            b'>' if self.peek(1) == Some(b'=') => Ok(self.eat_n(2, TokenType::Ge)),
            b'>' => Ok(self.eat_one(TokenType::Gt)),

            b'0'..=b'9' => self.scan_number(),
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.scan_ident(),
            _ => Err(self.make_err(&format!("无法识别的字符 '{}'", b as char))),
        }
    }

    fn make_err(&self, msg: &str) -> LexerError {
        LexerError::Tokenize {
            line: self.line,
            column: self.column,
            message: msg.to_string(),
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(b) = self.cur_byte() {
            if b.is_ascii_whitespace() {
                self.advance();
            } else {
                break;
            }
        }
    }

    fn skip_line_comment(&mut self) {
        while let Some(b) = self.cur_byte() {
            self.advance();
            if b == b'\n' {
                break;
            }
        }
    }

    fn skip_block_comment(&mut self) -> Result<(), LexerError> {
        self.advance();
        self.advance();
        while let Some(b) = self.cur_byte() {
            if b == b'*' && self.peek(1) == Some(b'/') {
                self.advance();
                self.advance();
                return Ok(());
            }
            self.advance();
        }
        Err(self.make_err("未结束的块注释"))
    }

    fn scan_ident(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        while let Some(b) = self.cur_byte() {
            if b.is_ascii_alphanumeric() || b == b'_' {
                self.advance();
            } else {
                break;
            }
        }
        let text = &self.source[s..self.pos];
        let kind = keyword_from_spelling(text).unwrap_or(TokenType::Ident);
        self.emit_text(kind, s, l, c)
    }

    fn scan_number(&mut self) -> Result<Token, LexerError> {
        if self.cur_byte() == Some(b'0') {
            if matches!(self.peek(1), Some(b'x' | b'X')) {
                return self.scan_hex_number();
            }
            if matches!(self.peek(1), Some(b'b' | b'B')) {
                return self.scan_binary_int();
            }
            if self.peek(1) == Some(b'.') {
                return self.scan_dec_float();
            }
            if matches!(self.peek(1), Some(b'e' | b'E')) {
                return self.scan_dec_float();
            }
            if self.peek(1).is_none() {
                let s = self.pos;
                let l = self.line;
                let c = self.column;
                self.advance();
                self.eat_int_suffix();
                return self.emit_text(TokenType::IntLit, s, l, c);
            }
            if self.peek(1) == Some(b'0') {
                return self.scan_octal_or_int();
            }
            if self
                .peek(1)
                .is_some_and(|d| d.is_ascii_digit() && d < b'8')
            {
                return self.scan_octal_or_int();
            }
            if self.peek(1).is_some_and(|b| b.is_ascii_digit()) {
                // 0 后跟 8/9：非八进制，拒绝
                return Err(self.make_err("无效的八进制/十进制：0 后出现了 8 或 9（若需十进制，勿写前导 0）"));
            }
            // 单独的 0 接整型后缀或其它分隔符
            let s = self.pos;
            let l = self.line;
            let c = self.column;
            self.advance();
            self.eat_int_suffix();
            return self.emit_text(TokenType::IntLit, s, l, c);
        }
        self.scan_dec_int_or_float()
    }

    /// 0[0-7]... 与非法 8/9
    fn scan_octal_or_int(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.advance();
        let mut cont = true;
        while cont {
            let Some(b) = self.cur_byte() else { break };
            if b'0' <= b && b <= b'7' {
                self.advance();
            } else if b == b'\'' {
                self.advance();
                if !self.cur_byte().is_some_and(|b| b'0' <= b && b <= b'7') {
                    return Err(self.make_err("八进制中分隔后应为 0-7"));
                }
                self.advance();
            } else if b'8' <= b && b <= b'9' {
                return Err(self.make_err("无效的八进制数字（含 8/9）"));
            } else {
                cont = false;
            }
        }
        self.eat_int_suffix();
        self.emit_text(TokenType::IntLit, s, l, c)
    }

    fn scan_binary_int(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.advance();
        self.advance();
        let mut any = false;
        loop {
            let Some(b) = self.cur_byte() else { break };
            if b == b'0' || b == b'1' {
                any = true;
                self.advance();
            } else if b == b'\'' {
                self.advance();
                if !matches!(self.cur_byte(), Some(b'0' | b'1')) {
                    return Err(self.make_err("二进制分隔后应为 0/1"));
                }
                self.advance();
            } else {
                break;
            }
        }
        if !any {
            return Err(self.make_err("二进制字面量中缺少 0/1"));
        }
        self.eat_int_suffix();
        self.emit_text(TokenType::IntLit, s, l, c)
    }

    fn scan_hex_number(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.advance();
        self.advance();
        let any_left = self.scan_hex_mantissa()?;
        if self.cur_byte() == Some(b'.') {
            self.advance();
            let any_right = self.scan_hex_mantissa()?;
            if !any_left && !any_right {
                return Err(self.make_err("十六进制浮点无有效尾数位"));
            }
            if !matches!(self.cur_byte(), Some(b'p' | b'P')) {
                return Err(self.make_err("包含小数点的十六进制浮点需要 p 指数"));
            }
            self.eat_p_exponent()?;
            self.eat_float_suffix()?;
            return self.emit_text(TokenType::FloatLit, s, l, c);
        }
        if self.cur_byte() == Some(b'p') || self.cur_byte() == Some(b'P') {
            if !any_left {
                return Err(self.make_err("0x1p+0 形式在 p 前需有十六进制尾数"));
            }
            self.eat_p_exponent()?;
            self.eat_float_suffix()?;
            return self.emit_text(TokenType::FloatLit, s, l, c);
        }
        if !any_left {
            return Err(self.make_err("十六进制整型无有效数字"));
        }
        self.eat_int_suffix();
        self.emit_text(TokenType::IntLit, s, l, c)
    }

    /// 读入一段十十六进制位（可含 '），无数字则 any=false
    fn scan_hex_mantissa(&mut self) -> Result<bool, LexerError> {
        let mut any = false;
        loop {
            let Some(b) = self.cur_byte() else { break };
            if b.is_ascii_hexdigit() {
                any = true;
                self.advance();
            } else if b == b'\'' {
                self.advance();
                if !self.cur_byte().is_some_and(|b| b.is_ascii_hexdigit()) {
                    return Err(self.make_err("十六进制中 ' 后缺少十六进制位"));
                }
                self.advance();
                any = true;
            } else {
                break;
            }
        }
        Ok(any)
    }

    fn eat_p_exponent(&mut self) -> Result<(), LexerError> {
        self.advance();
        if self.cur_byte() == Some(b'+') || self.cur_byte() == Some(b'-') {
            self.advance();
        }
        let mut d = 0u32;
        while let Some(b) = self.cur_byte() {
            if b.is_ascii_digit() {
                d += 1;
                self.advance();
            } else if b == b'\'' {
                self.advance();
                if !self.cur_byte().is_some_and(|b| b.is_ascii_digit()) {
                    return Err(self.make_err("指数段分隔不合法"));
                }
                d += 1;
                self.advance();
            } else {
                break;
            }
        }
        if d == 0 {
            return Err(self.make_err("p 后缺少十进制数字"));
        }
        Ok(())
    }

    /// 以 [1-9] 或 `scan_number` 已排除的 0 情形以外的十进制
    fn scan_dec_int_or_float(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        while self.cur_byte().is_some_and(|b| b.is_ascii_digit() || b == b'\'') {
            if self.cur_byte() == Some(b'\'') {
                self.advance();
                if !self.cur_byte().is_some_and(|b| b.is_ascii_digit()) {
                    return Err(self.make_err("十进制中 ' 后缺少数字"));
                }
            }
            self.advance();
        }
        if self.cur_byte() == Some(b'.') {
            return self.finish_dec_float(s, l, c);
        }
        if matches!(self.cur_byte(), Some(b'e' | b'E')) {
            return self.finish_dec_float(s, l, c);
        }
        self.eat_int_suffix();
        self.emit_text(TokenType::IntLit, s, l, c)
    }

    /// 以 '.' 起头的 .5e2
    fn scan_float_leading_dot(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.finish_dec_float(s, l, c)
    }

    /// 0.5 或已吃掉若干整数字符后遇到 .
    fn scan_dec_float(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.finish_dec_float(s, l, c)
    }

    /// 自当前位置起消费十进制浮点：可选整数/小数/指数/后缀
    fn finish_dec_float(&mut self, s: usize, l: usize, c: usize) -> Result<Token, LexerError> {
        if self.cur_byte() == Some(b'.') {
            self.advance();
        } else {
            while self.cur_byte().is_some_and(|b| b.is_ascii_digit() || b == b'\'') {
                if self.cur_byte() == Some(b'\'') {
                    self.advance();
                    if !self.cur_byte().is_some_and(|b| b.is_ascii_digit()) {
                        return Err(self.make_err("十进制中 ' 后缺少数字"));
                    }
                }
                self.advance();
            }
            if self.cur_byte() == Some(b'.') {
                self.advance();
            }
        }
        while self.cur_byte().is_some_and(|b| b.is_ascii_digit() || b == b'\'') {
            if self.cur_byte() == Some(b'\'') {
                self.advance();
                if !self.cur_byte().is_some_and(|b| b.is_ascii_digit()) {
                    return Err(self.make_err("十进制中 ' 后缺少数字"));
                }
            }
            self.advance();
        }
        if matches!(self.cur_byte(), Some(b'e' | b'E')) {
            self.advance();
            if self.cur_byte() == Some(b'+') || self.cur_byte() == Some(b'-') {
                self.advance();
            }
            let mut d = 0u32;
            while self.cur_byte().is_some_and(|b| b.is_ascii_digit() || b == b'\'') {
                if self.cur_byte() == Some(b'\'') {
                    self.advance();
                    if !self.cur_byte().is_some_and(|b| b.is_ascii_digit()) {
                        return Err(self.make_err("指数段分隔不合法"));
                    }
                }
                d += 1;
                self.advance();
            }
            if d == 0 {
                return Err(self.make_err("浮点指数字段缺少数字"));
            }
        }
        self.eat_float_suffix()?;
        self.emit_text(TokenType::FloatLit, s, l, c)
    }

    /// 整型后缀：允许 u/U 与 l/L 的合法组合（课程实验可宽松匹配）
    fn eat_int_suffix(&mut self) {
        while let Some(b) = self.cur_byte() {
            if !matches!(b, b'u' | b'U' | b'l' | b'L') {
                break;
            }
            self.advance();
        }
    }

    /// 浮点后缀：df dd dl 或 f F l L
    fn eat_float_suffix(&mut self) -> Result<(), LexerError> {
        if self.source[self.pos..].starts_with("df")
            || self.source[self.pos..].starts_with("dd")
            || self.source[self.pos..].starts_with("dl")
        {
            self.advance();
            self.advance();
            return Ok(());
        }
        if let Some(b) = self.cur_byte() {
            if b == b'f' || b == b'F' || b == b'l' || b == b'L' {
                self.advance();
            }
        }
        Ok(())
    }

    // --- 字符/字符串（通用转义，支持 \n \t \\ \' \" \? \0-7 \x \u \U）
    fn scan_char_literal(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        // 前缀
        if self.source[self.pos..].starts_with("u8") {
            self.advance();
            self.advance();
        } else if matches!(self.cur_byte(), Some(b'u' | b'U' | b'L')) {
            self.advance();
        }
        if self.cur_byte() != Some(b'\'') {
            return Err(self.make_err("字符常量应以 ' 开始"));
        }
        self.advance();
        self.skip_char_body(b'\'', false)?;
        if self.cur_byte() != Some(b'\'') {
            return Err(self.make_err("未结束的字符常量"));
        }
        self.advance();
        self.emit_text(TokenType::CharLit, s, l, c)
    }

    fn scan_string_literal(&mut self) -> Result<Token, LexerError> {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        if self.source[self.pos..].starts_with("u8") {
            self.advance();
            self.advance();
        } else if matches!(self.cur_byte(), Some(b'u' | b'U' | b'L')) {
            self.advance();
        }
        if self.cur_byte() != Some(b'\"') {
            return Err(self.make_err("字符串应以 \" 开始"));
        }
        self.advance();
        self.skip_char_body(b'\"', true)?;
        if self.cur_byte() != Some(b'\"') {
            return Err(self.make_err("未结束的字符串字面量"));
        }
        self.advance();
        self.emit_text(TokenType::StringLit, s, l, c)
    }

    /// 在引号后扫描至 delim（' 或 "），is_string 为 true 时不因换行外停止（C 中未用续行，遇 \n 报错）
    fn skip_char_body(&mut self, delim: u8, is_string: bool) -> Result<(), LexerError> {
        while let Some(b) = self.cur_byte() {
            if b == b'\\' {
                self.advance();
                if self.is_at_end() {
                    return Err(self.make_err("反斜杠转义在文件末尾被截断"));
                }
                let e = self.cur_byte().unwrap();
                if e == b'x' {
                    self.advance();
                    if !self
                        .cur_byte()
                        .is_some_and(|b| b.is_ascii_hexdigit())
                    {
                        return Err(self.make_err("\\x 后需十六进制"));
                    }
                    self.advance();
                    while self
                        .cur_byte()
                        .is_some_and(|b| b.is_ascii_hexdigit())
                    {
                        self.advance();
                    }
                    continue;
                }
                if e == b'u' {
                    self.advance();
                    for _ in 0..4 {
                        if !self
                            .cur_byte()
                            .is_some_and(|b| b.is_ascii_hexdigit())
                        {
                            return Err(self.make_err("\\u 需 4 位十六进制"));
                        }
                        self.advance();
                    }
                    continue;
                }
                if e == b'U' {
                    self.advance();
                    for _ in 0..8 {
                        if !self
                            .cur_byte()
                            .is_some_and(|b| b.is_ascii_hexdigit())
                        {
                            return Err(self.make_err("\\U 需 8 位十六进制"));
                        }
                        self.advance();
                    }
                    continue;
                }
                if matches!(e, b'0'..=b'7') {
                    self.advance();
                    let mut k = 1u8;
                    while k < 3
                        && self
                            .cur_byte()
                            .is_some_and(|b| matches!(b, b'0'..=b'7'))
                    {
                        self.advance();
                        k += 1;
                    }
                    continue;
                }
                // 单字符转义
                self.advance();
                continue;
            }
            if b == delim {
                return Ok(());
            }
            if b == b'\n' {
                if is_string {
                    return Err(self.make_err("字符串中不允许未转义的换行"));
                }
                return Err(self.make_err("字符常量中不允许换行"));
            }
            self.advance();
        }
        Err(self.make_err("未结束的字符或字符串（缺结束引号）"))
    }

    // --- 底层移动

    fn mark_here(&self, len: usize) -> TokenPos {
        TokenPos::new(self.line, self.column, self.pos, len)
    }

    fn emit_text(
        &self,
        kind: TokenType,
        start: usize,
        start_line: usize,
        start_col: usize,
    ) -> Result<Token, LexerError> {
        let len = self.pos - start;
        let pos = TokenPos::new(start_line, start_col, start, len);
        let text = self.source[start..self.pos].to_string();
        Ok(Token::new(kind, text, pos))
    }

    fn eat_one(&mut self, k: TokenType) -> Token {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        self.advance();
        self.emit_infallible(k, s, l, c)
    }

    fn eat_n(&mut self, n: usize, k: TokenType) -> Token {
        let s = self.pos;
        let l = self.line;
        let c = self.column;
        for _ in 0..n {
            self.advance();
        }
        self.emit_infallible(k, s, l, c)
    }

    fn emit_infallible(&self, k: TokenType, s: usize, l: usize, c: usize) -> Token {
        let pos = TokenPos::new(l, c, s, self.pos - s);
        let text = self.source[s..self.pos].to_string();
        Token::new(k, text, pos)
    }

    fn advance(&mut self) {
        if self.pos >= self.bytes.len() {
            return;
        }
        let b = self.bytes[self.pos];
        if b == b'\n' {
            self.line = self.line.saturating_add(1);
            self.column = 1;
        } else {
            self.column = self.column.saturating_add(1);
        }
        self.pos += 1;
    }

    #[inline]
    fn cur_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn peek(&self, off: usize) -> Option<u8> {
        self.bytes.get(self.pos + off).copied()
    }

    fn is_at_end(&self) -> bool {
        self.pos >= self.bytes.len()
    }
}
