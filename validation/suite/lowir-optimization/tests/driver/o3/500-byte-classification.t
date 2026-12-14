extern "C" __attribute__((noinline)) unsigned classify(const unsigned char *data, unsigned length)
{
  unsigned result = 0;
  for (unsigned i = 0; i < length; ++i) {
    unsigned char c = data[i];
    unsigned char value = 255;
    if (static_cast<unsigned char>(c - 'A') < 26) value = c - 'A';
    if (static_cast<unsigned char>(c - 'a') < 26) value = c - 'a' + 26;
    if (static_cast<unsigned char>(c - '0') < 10) value = c - '0' + 52;
    if (c == '+') value = 62;
    if (c == '/') value = 63;
    result = result * 33u + value;
  }
  return result;
}

extern "C" __attribute__((noinline)) unsigned encode(const unsigned char *data, unsigned length)
{
  unsigned result = 0;
  for (unsigned i = 0; i < length; ++i) {
    unsigned char key = static_cast<unsigned char>(static_cast<unsigned long long>(data[i]) >> 2);
    unsigned char offset = 65;
    if (key >= 26) offset = 71;
    if (key >= 52) offset = 252;
    if (key == 62) offset = 237;
    if (key == 63) offset = 240;
    result = result * 33u + static_cast<unsigned char>(key + offset);
  }
  return result;
}

int main()
{
  const char alphabet[] = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  unsigned char data[256];
  unsigned expected = 0;
  unsigned encoded = 0;
  for (unsigned i = 0; i < 256; ++i) {
    data[i] = static_cast<unsigned char>(i);
    unsigned value = 255;
    for (unsigned j = 0; j < 64; ++j)
      if (i == static_cast<unsigned char>(alphabet[j])) value = j;
    if (classify(data + i, 1) != value || encode(data + i, 1) != static_cast<unsigned char>(alphabet[i >> 2]))
      return 1;
    expected = expected * 33u + value;
    encoded = encoded * 33u + static_cast<unsigned char>(alphabet[i >> 2]);
  }
  return classify(data, 256) != expected || encode(data, 256) != encoded;
}
