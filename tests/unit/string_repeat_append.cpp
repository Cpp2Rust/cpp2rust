#include <cassert>
#include <cstdio>
#include <string>

void append_to_reference(std::string &s) { s.append(1, 'r'); }

char append_and_get(std::string &s) {
  s.push_back('n');
  return 'q';
}

// The arguments are evaluated before the string is modified.
void modify_from_own_size() {
  std::string s;
  s.push_back(static_cast<char>('a' + s.size()));
  s.push_back(static_cast<char>('a' + s.size()));
  s.push_back(s[0]);
  assert(s == "aba");
  s.resize(s.size() - 1);
  assert(s == "ab" && s.size() == 2);
  std::string *p = &s;
  p->push_back(static_cast<char>('a' + p->size()));
  p->resize(p->size() - 1);
  assert(s == "ab");
  s.push_back(append_and_get(s));
  assert(s == "abnq");
}

int main() {
  const std::size_t lengths[] = {0, 1, 2, 3, 7, 8, 15, 16, 31, 64};
  const std::size_t counts[] = {0, 1, 2, 3, 8, 33};
  const char characters[] = {0,  1,  2,  7,   9,   10,   13,   31,  32, 42,
                             65, 90, 97, 100, 127, -128, -127, -64, -2, -1};
  const char initial[] = {'a', 0, 'b', -128, -1};
  std::size_t cases = 0;
  for (std::size_t length : lengths) {
    for (std::size_t count : counts) {
      for (char character : characters) {
        for (int shrink = 0; shrink < 2; ++shrink) {
          std::string s(length, 'x');
          for (std::size_t i = 0; i < length; ++i)
            s[i] = initial[i % std::size_t(sizeof(initial))];
          if (shrink)
            s.shrink_to_fit();
          s.append(count, character);
          assert(s.size() == length + count);
          const char *data = s.data();
          for (std::size_t i = 0; i < length + count; ++i)
            assert(data[i] == (i < length
                                   ? initial[i % std::size_t(sizeof(initial))]
                                   : character));
          assert(data[s.size()] == 0);
          ++cases;
        }
      }
    }
  }
  std::string unboxed = "a";
  unboxed.append(2, 'b');
  assert(unboxed == "abb");
  std::string indirect = "c";
  append_to_reference(indirect);
  assert(indirect == "cr");
  std::string *pointer = &indirect;
  pointer->append(std::size_t(0), '\0');
  assert(indirect == "cr");
  std::string chained = "a";
  chained.append(3, 'x').append(2, 'y');
  assert(chained == "axxxyy");
  std::string own = "abcd";
  own.append(own.c_str() + 1, 2);
  assert(own == "abcdbc");
  own.replace(0, 1, own.c_str() + 2, 2);
  assert(own == "cdbcdbc");
  printf("checked %zu appends\n", cases);
  modify_from_own_size();
  return 0;
}
