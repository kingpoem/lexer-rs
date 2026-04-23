/* Lexer coverage: C23 关键字尽可能多的片段（不依赖预处理；部分行仅服务词法） */

_Static_assert(1, "ok");
static_assert(1, "ok");

alignas(8) int aligned_x;
_Alignas(8) int aligned_y;

static constexpr unsigned long long mask = 1'000ULL;

static thread_local int tls_file;
static _Thread_local int tls_file_b;

extern int ext_declared_elsewhere;

static inline int inline_fn(void) { return 0; }

void keyword_rich(void)
{
    auto int stack_like = 0;
    bool flag = true;
    _Bool legacy_bool = false;

    char c = 'a';
    short s;
    int i;
    long l;
    signed si;
    unsigned u;
    float f;
    double d;
    void *vp = nullptr;

    register int reg_hint = 0;
    volatile int vol = 0;
    const int ro = 0;
    int *restrict rp = &i;

    if (i == 0) {
        (void)stack_like;
    } else if (i != 0) {
        (void)flag;
    }

    switch (i) {
    case 0:
        break;
    default:
        break;
    }

    while (0) {
        continue;
    }
    do {
        break;
    } while (0);
    for (;;) {
        break;
    }

    goto end;
end:
    (void)legacy_bool;

    (void)sizeof(int);
    (void)alignof(int);
    (void)_Alignof(int);

    struct S {
        int m;
    } sv;
    union U {
        int a;
        float b;
    } uv;
    enum E { EA, EB } ev;

    typedef int MyInt;
    MyInt mi = 0;

    extern int ext_linkage;
    static int block_static;
    (void)ext_linkage;
    (void)block_static;

    (void)inline_fn;

    _Noreturn void die(void);
    (void)die;

    int *p = &i;
    int *q = p;
    *q = 1;

    sv.m = 1;
    (void)uv.a;
    (void)ev;

    (void)_Generic(i, int : 0, default : 1);

    typeof(i) t1 = 0;
    typeof_unqual(int) t2 = 0;
    (void)t1;
    (void)t2;

    _Complex float cf;
    (void)cf;

    _BitInt(32) wide_bit = 0;
    _Atomic(int) *atom_p = 0;
    (void)wide_bit;
    (void)atom_p;

    (void)c;
    (void)s;
    (void)l;
    (void)si;
    (void)u;
    (void)f;
    (void)d;
    (void)vp;
    (void)reg_hint;
    (void)vol;
    (void)ro;
    (void)rp;
    (void)p;
    (void)q;
    (void)mi;
    (void)tls_file;
    (void)tls_file_b;
    (void)mask;
    (void)aligned_x;
    (void)aligned_y;
    (void)ext_declared_elsewhere;

    return;
}
