/* Lexer coverage: 字符常量、字符串字面量、前缀与转义（尽量避免 uchar.h，便于 macOS 环境） */

#include <wchar.h>

int string_char_scan(void)
{
    char a = 'a';
    char nl = '\n';
    char tab = '\t';
    char bs = '\\';
    char sq = '\'';
    char dq = '\"';
    char qm = '\?';
    char oct = '\101';
    char hex = '\x41';
    char uni = '\u0041';
    char uni32 = '\U00000042';

    const char *s0 = "plain";
    const char *s1 = "line1\nline2\t\"quoted\"";
    const char *s2 = "concat " "parts";

    const unsigned char *u8s = u8"utf8 string";
    const wchar_t *ws = L"wide";

    const unsigned short *u16 = u"utf-16";
    const unsigned int *u32 = U"utf-32";

    char u8c = u8'A';
    wchar_t Lc = L'Z';
    unsigned short uc = u'\u2026';
    unsigned int Uc = U'\U00002260';

    (void)a;
    (void)nl;
    (void)tab;
    (void)bs;
    (void)sq;
    (void)dq;
    (void)qm;
    (void)oct;
    (void)hex;
    (void)uni;
    (void)uni32;
    (void)s0;
    (void)s1;
    (void)s2;
    (void)u8s;
    (void)ws;
    (void)u16;
    (void)u32;
    (void)u8c;
    (void)Lc;
    (void)uc;
    (void)Uc;

    return 0;
}
