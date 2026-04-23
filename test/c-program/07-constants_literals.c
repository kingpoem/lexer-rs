/* Lexer coverage: 整型/浮点常量形态（C23 向：二进制、分隔符等） */

int constants_scan(void)
{
    int d = 42;
    int oct = 0777;
    int hex = 0x1F;
    int HEX = 0XBeef;
    int bin = 0b1010;
    int BIN = 0B11;

    unsigned u1 = 123u;
    unsigned u2 = 123U;
    long l1 = 1L;
    long long ll1 = 9LL;
    unsigned long ul1 = 10UL;
    unsigned long long ull1 = 11ull;

    int sep = 1'000'000;
    unsigned long sep2 = 0xFF'00'00UL;

    double f1 = .5;
    double f2 = 3.14;
    double f3 = 1e10;
    double f4 = 2.5E-3;
    float fs = 1.5f;
    long double ld = 1.5L;

    double hx = 0x1.8p+1;
    double hX = 0X1.fp-4;

    (void)d;
    (void)oct;
    (void)hex;
    (void)HEX;
    (void)bin;
    (void)BIN;
    (void)u1;
    (void)u2;
    (void)l1;
    (void)ll1;
    (void)ul1;
    (void)ull1;
    (void)sep;
    (void)sep2;
    (void)f1;
    (void)f2;
    (void)f3;
    (void)f4;
    (void)fs;
    (void)ld;
    (void)hx;
    (void)hX;

    return 0;
}
