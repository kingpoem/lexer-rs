/* Lexer coverage: 标识符形态（与关键字区分、下划线、数字段） */

int Ident_With_Upper = 1;
int _leading_underscore = 2;
int __dunder_style = 3;
int mixedCaseToken = 4;
int snake_case_name = 5;
int id2with9digits = 6;

typedef struct {
    int nested_member;
} OuterSt;

int ident_use(void)
{
    int i = Ident_With_Upper;
    i = _leading_underscore + __dunder_style;
    i = mixedCaseToken * snake_case_name - id2with9digits;

    OuterSt st;
    st.nested_member = i;

    (void)st;
    return 0;
}
