int omitted(int condition, int fallback)
{
    return condition ?: fallback;
}

int explicit(int condition, int selected, int fallback)
{
    return condition ? selected : fallback;
}
