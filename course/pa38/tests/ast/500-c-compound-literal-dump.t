struct Record { int value; };

int get(void)
{
    return ((struct Record){.value = 5}).value
        + ((struct { int value; }){7}).value
        + (enum Code { ready = 11 }){ready};
}
