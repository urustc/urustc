int main() {
    int n = 4;
    int &r = n;
    return auto{r} != 4;
}
