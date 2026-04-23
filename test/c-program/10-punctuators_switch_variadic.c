/* Lexer coverage: 符号 — 括号/花括号/方括号、逗号分号冒号、省略号、标号 */

typedef struct {
    int arr[4];
} WithArray;

void variadic_func(int count, ...);

int punct_demo(int x)
{
    int xs[] = {1, 2, 3};
    WithArray wa = {{0, 1, 2, 3}};

    switch (x) {
    case 0:
    case 1:
        break;
    case 2:
        goto done;
    default:
        break;
    }

    variadic_func(3, 1, 2, 3);

done:
    (void)xs;
    (void)wa;
    return 0;
}
