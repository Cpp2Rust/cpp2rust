#include <cstdio>

unsigned rows[2][2] = {{0, 10}, {20, 30}};

template <class T> void test() {
  T a[] = {10, 20, 30, 40};
  int i = 0;
  a[i++] += 5;
  T compound = (a[i++] += 5);
  T assigned = (a[i++] = 99);
  std::printf("%d %d %d: %d %d %d %d\n", i, (int)compound, (int)assigned,
              (int)a[0], (int)a[1], (int)a[2], (int)a[3]);
}

int main() {
  test<unsigned>();
  test<short>();
  int row = 0;
  unsigned nested = (rows[rows[row++][0]][0] += 1);
  std::printf("%d %u %u\n", row, nested, rows[0][0]);
  struct Slot {
    unsigned &value;
  };
  unsigned index = 0, other = 77;
  Slot slots[] = {{index}, {other}};
  unsigned member = (slots[index].value += 1);
  std::printf("%u %u %u\n", index, other, member);
  index = 0;
  member = (slots[index].value = 1);
  std::printf("%u %u %u\n", index, other, member);
  int values[2] = {1, 2};
  int *p = values + 1;
  int j = 0;
  int *q = (*(&p + j++) -= 1);
  std::printf("%d %d %d\n", j, p == values, q == values);
  bool flags[] = {false};
  int i = 0;
  bool result = (flags[i++] += 0.5);
  std::printf("%d %d %d\n", i, (int)result, (int)flags[0]);
}
