/* Lexer coverage: README 运算符与标点组合 */

typedef struct {
    int field;
} NodeT;

int op_demo(int argc, char **argv)
{
    int a = 1, b = 2, c = 3;
    int x;
    NodeT node = {0};
    NodeT *nodep = &node;

    x = +a;
    x = -a;
    x = a + b;
    x = a - b;
    x = a * b;
    x = a / b;
    x = a % b;

    x = a++;
    x = ++a;
    x = a--;
    x = --a;

    (void)(a < b);
    (void)(a > b);
    (void)(a <= b);
    (void)(a >= b);
    (void)(a == b);
    (void)(a != b);

    (void)(a & b);
    (void)(a | b);
    (void)(a ^ b);
    (void)(~a);
    (void)(a << 1);
    (void)(a >> 1);

    (void)(a && b);
    (void)(a || b);
    (void)(!a);

    a = b;
    a += b;
    a -= b;
    a *= b;
    a /= b;
    a %= b;
    a &= b;
    a |= b;
    a ^= b;
    a <<= 1;
    a >>= 1;

    x = a ? b : c;

    (void)argv;
    (void)argc;
    (void)nodep->field;

    return 0;
}
