#include <cstdio>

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
  bool flags[] = {false};
  int i = 0;
  bool result = (flags[i++] += 0.5);
  std::printf("%d %d %d\n", i, (int)result, (int)flags[0]);
}
