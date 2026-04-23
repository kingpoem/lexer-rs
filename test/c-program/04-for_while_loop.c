int main(void)
{
    int i, total;
    total = 0;

    for (i = 0; i < 5; i = i + 1) {
        total = total + i;
    }

    while (total > 0) {
        total = total - 1;
    }
    return 0;
}
