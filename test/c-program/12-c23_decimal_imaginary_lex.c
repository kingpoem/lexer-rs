/*
 * 词法用例：_Decimal* / _Imaginary 关键字与 df/dd/dl 后缀。
 * 说明：常见 Clang 构建未启用十进制浮点/虚部类型，本文件可能无法通过 `clang -c`；
 *      仍保留作 README 标准下的 lexer 输入样本。
 */

void lex_decimal_imaginary_keywords(void)
{
    _Decimal32 d32 = 1.5df;
    _Decimal64 d64 = 2.5dd;
    _Decimal128 d128 = 3.5dl;
    _Imaginary float imf;

    (void)d32;
    (void)d64;
    (void)d128;
    (void)imf;
}
