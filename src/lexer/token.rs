use std::fmt;
use strum::{Display, EnumIter, EnumString, VariantNames};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, Display, EnumString, EnumIter, VariantNames,
)]
pub enum TokenType {
    // === 关键字 ===
    #[strum(serialize = "_Alignas")]
    Alignas,
    #[strum(serialize = "_Alignof")]
    Alignof,
    #[strum(serialize = "_Atomic")]
    Atomic,
    #[strum(serialize = "_BitInt")]
    BitInt,
    #[strum(serialize = "_Bool")]
    Bool,
    #[strum(serialize = "_Complex")]
    Complex,
    #[strum(serialize = "_Decimal128")]
    Decimal128,
    #[strum(serialize = "_Decimal32")]
    Decimal32,
    #[strum(serialize = "_Decimal64")]
    Decimal64,
    #[strum(serialize = "_Generic")]
    Generic,
    #[strum(serialize = "_Imaginary")]
    Imaginary,
    #[strum(serialize = "_Noreturn")]
    Noreturn,
    #[strum(serialize = "_Static_assert")]
    StaticAssert,
    #[strum(serialize = "_Thread_local")]
    ThreadLocal,
    #[strum(serialize = "alignas")]
    Alignas2,
    #[strum(serialize = "alignof")]
    Alignof2,
    #[strum(serialize = "auto")]
    Auto,
    #[strum(serialize = "bool")]
    Bool2,
    #[strum(serialize = "break")]
    Break,
    #[strum(serialize = "case")]
    Case,
    #[strum(serialize = "char")]
    Char,
    #[strum(serialize = "const")]
    Const,
    #[strum(serialize = "constexpr")]
    Constexpr,
    #[strum(serialize = "continue")]
    Continue,
    #[strum(serialize = "default")]
    Default,
    #[strum(serialize = "do")]
    Do,
    #[strum(serialize = "double")]
    Double,
    #[strum(serialize = "else")]
    Else,
    #[strum(serialize = "enum")]
    Enum,
    #[strum(serialize = "extern")]
    Extern,
    #[strum(serialize = "false")]
    False,
    #[strum(serialize = "float")]
    Float,
    #[strum(serialize = "for")]
    For,
    #[strum(serialize = "goto")]
    Goto,
    #[strum(serialize = "if")]
    If,
    #[strum(serialize = "inline")]
    Inline,
    #[strum(serialize = "int")]
    Int,
    #[strum(serialize = "long")]
    Long,
    #[strum(serialize = "nullptr")]
    Nullptr,
    #[strum(serialize = "register")]
    Register,
    #[strum(serialize = "restrict")]
    Restrict,
    #[strum(serialize = "return")]
    Return,
    #[strum(serialize = "short")]
    Short,
    #[strum(serialize = "signed")]
    Signed,
    #[strum(serialize = "sizeof")]
    Sizeof,
    #[strum(serialize = "static")]
    Static,
    #[strum(serialize = "static_assert")]
    StaticAssert2,
    #[strum(serialize = "struct")]
    Struct,
    #[strum(serialize = "switch")]
    Switch,
    #[strum(serialize = "thread_local")]
    ThreadLocal2,
    #[strum(serialize = "true")]
    True,
    #[strum(serialize = "typedef")]
    Typedef,
    #[strum(serialize = "typeof")]
    Typeof,
    #[strum(serialize = "typeof_unqual")]
    TypeofUnqual,
    #[strum(serialize = "union")]
    Union,
    #[strum(serialize = "unsigned")]
    Unsigned,
    #[strum(serialize = "void")]
    Void,
    #[strum(serialize = "volatile")]
    Volatile,
    #[strum(serialize = "while")]
    While,

    // === 字面量 / 标识符 / 特殊 ===
    IntLit,
    FloatLit,
    CharLit,
    StringLit,
    Ident,
    #[strum(serialize = "EOF")]
    Eof,
    /// 预留：词法错误 token（本分析器以 `Result` 报告错误，一般不产生）
    Error,

    // === 符号 / 分组 ===
    #[strum(serialize = "(")]
    LParen,
    #[strum(serialize = ")")]
    RParen,
    /// `{`：若需源码符号请见 `Token::text`（strum 属性中无法安全写入裸 `}`）
    LBrace,
    /// `}`：若需源码符号请见 `Token::text`
    RBrace,
    #[strum(serialize = "[")]
    LBrack,
    #[strum(serialize = "]")]
    RBrack,
    #[strum(serialize = ";")]
    Semi,
    #[strum(serialize = ",")]
    Comma,
    #[strum(serialize = ":")]
    Colon,
    #[strum(serialize = "...")]
    Ellipsis,
    #[strum(serialize = "#")]
    Hash,
    #[strum(serialize = ".")]
    Dot,
    #[strum(serialize = "->")]
    Arrow,

    // === 运算与赋值等 ===
    #[strum(serialize = "+")]
    Plus,
    #[strum(serialize = "-")]
    Minus,
    #[strum(serialize = "*")]
    Star,
    #[strum(serialize = "/")]
    Slash,
    #[strum(serialize = "%")]
    Percent,
    #[strum(serialize = "++")]
    Inc,
    #[strum(serialize = "--")]
    Dec,
    #[strum(serialize = "&")]
    BitAnd,
    #[strum(serialize = "|")]
    BitOr,
    #[strum(serialize = "^")]
    Xor,
    #[strum(serialize = "~")]
    Tilde,
    #[strum(serialize = "<<")]
    Shl,
    #[strum(serialize = ">>")]
    Shr,
    #[strum(serialize = "&&")]
    And,
    #[strum(serialize = "||")]
    Or,
    #[strum(serialize = "!")]
    Not,
    #[strum(serialize = "?")]
    QMark,
    #[strum(serialize = "==")]
    Eq,
    #[strum(serialize = "!=")]
    Ne,
    #[strum(serialize = "<")]
    Lt,
    #[strum(serialize = ">")]
    Gt,
    #[strum(serialize = "<=")]
    Le,
    #[strum(serialize = ">=")]
    Ge,
    #[strum(serialize = "=")]
    Assign,
    #[strum(serialize = "+=")]
    PlusAssign,
    #[strum(serialize = "-=")]
    MinusAssign,
    #[strum(serialize = "*=")]
    StarAssign,
    #[strum(serialize = "/=")]
    SlashAssign,
    #[strum(serialize = "%=")]
    PercentAssign,
    #[strum(serialize = "&=")]
    AndAssign,
    #[strum(serialize = "|=")]
    OrAssign,
    #[strum(serialize = "^=")]
    XorAssign,
    #[strum(serialize = "<<=")]
    ShlAssign,
    #[strum(serialize = ">>=")]
    ShrAssign,
}

impl TokenType {
    /// 是否为 C 关键字变体
    pub fn is_keyword(self) -> bool {
        use TokenType::*;
        matches!(
            self,
            Alignas
                | Alignof
                | Atomic
                | BitInt
                | Bool
                | Complex
                | Decimal128
                | Decimal32
                | Decimal64
                | Generic
                | Imaginary
                | Noreturn
                | StaticAssert
                | ThreadLocal
                | Alignas2
                | Alignof2
                | Auto
                | Bool2
                | Break
                | Case
                | Char
                | Const
                | Constexpr
                | Continue
                | Default
                | Do
                | Double
                | Else
                | Enum
                | Extern
                | False
                | Float
                | For
                | Goto
                | If
                | Inline
                | Int
                | Long
                | Nullptr
                | Register
                | Restrict
                | Return
                | Short
                | Signed
                | Sizeof
                | Static
                | StaticAssert2
                | Struct
                | Switch
                | ThreadLocal2
                | True
                | Typedef
                | Typeof
                | TypeofUnqual
                | Union
                | Unsigned
                | Void
                | Volatile
                | While
        )
    }

    pub fn category_id(self) -> u8 {
        use TokenType::*;
        if self.is_keyword() {
            return 1;
        }
        match self {
            Ident => 2,
            IntLit | FloatLit | CharLit | StringLit => 3,
            LParen | RParen | LBrace | RBrace | LBrack | RBrack | Semi | Comma | Colon
            | Ellipsis | Hash | Dot | Arrow => 5,
            Eof | Error => 0,
            _ => 4,
        }
    }

    /// 粗分类（实验报告、分类统计时可用）
    #[allow(dead_code)]
    pub fn category(&self) -> &'static str {
        use TokenType::*;
        if self.is_keyword() {
            return "关键字";
        }
        match self {
            IntLit | FloatLit => "常量",
            CharLit => "字符常量",
            StringLit => "字符串字面量",
            Ident => "标识符",
            Eof => "文件尾",
            Error => "词法错误",
            LParen | RParen | LBrace | RBrace | LBrack | RBrack | Semi | Comma | Colon
            | Ellipsis | Hash | Dot | Arrow => "符号/标点",
            _ => "运算符",
        }
    }
}

/// 在标识符扫描后，根据原文判断是否为 C23 关键字
pub fn keyword_from_spelling(s: &str) -> Option<TokenType> {
    s.parse::<TokenType>().ok().filter(|k| k.is_keyword())
}

/// 源码位置：行/列 1-based；`offset` / `len` 为 UTF-8 字节
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TokenPos {
    /// 行号 1-based
    pub line: usize,
    /// 列号 1-based
    pub column: usize,
    /// 起始字节 0-based
    pub offset: usize,
    /// 片段字节长度
    pub len: usize,
}

impl TokenPos {
    pub fn new(line: usize, column: usize, offset: usize, len: usize) -> Self {
        Self {
            line,
            column,
            offset,
            len,
        }
    }

    /// 紧挨 token 之后的字节偏移
    #[allow(dead_code)]
    pub fn end_offset(self) -> usize {
        self.offset + self.len
    }

    /// 结束列（在 ASCII/单字节等宽假设下，与 `line` 上从 `column` 起计数的字符数一致）
    #[allow(dead_code)]
    pub fn end_column(self) -> usize {
        self.column + self.len
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Token {
    pub kind: TokenType,
    pub text: String,
    pub pos: TokenPos,
}

impl Token {
    pub fn new(kind: TokenType, text: String, pos: TokenPos) -> Self {
        Self { kind, text, pos }
    }

    /// 无原文片段（如 EOF）
    pub fn simple(kind: TokenType, pos: TokenPos) -> Self {
        Self {
            kind,
            text: String::new(),
            pos,
        }
    }

    pub fn is_eof(&self) -> bool {
        matches!(self.kind, TokenType::Eof)
    }
}

#[allow(dead_code)]
impl Token {
    pub fn is_keyword(&self) -> bool {
        self.kind.is_keyword()
    }

    pub fn is_operator(&self) -> bool {
        use TokenType::*;
        matches!(
            self.kind,
            Plus | Minus | Star | Slash | Percent
                | Inc | Dec
                | BitAnd | BitOr | Xor | Tilde | Shl | Shr
                | And | Or | Not
                | Eq | Ne | Lt | Gt | Le | Ge
                | Assign
                | PlusAssign | MinusAssign | StarAssign | SlashAssign | PercentAssign
                | AndAssign | OrAssign | XorAssign | ShlAssign | ShrAssign
                | QMark
        )
    }

    pub fn is_literal(&self) -> bool {
        matches!(self.kind, TokenType::IntLit | TokenType::FloatLit)
    }

    pub fn is_char_or_string_literal(&self) -> bool {
        matches!(self.kind, TokenType::CharLit | TokenType::StringLit)
    }

    pub fn is_ident(&self) -> bool {
        matches!(self.kind, TokenType::Ident)
    }

    pub fn is_error(&self) -> bool {
        matches!(self.kind, TokenType::Error)
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cat = self.kind.category_id();
        if self.text.is_empty() {
            write!(f, "（{}, {}）", cat, self.kind)
        } else {
            write!(f, "（{}, '{}'）", cat, self.text)
        }
    }
}

