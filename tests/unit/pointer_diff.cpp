#include <cassert>

// Pointer difference casts must not resolve to this type.
struct isize {
  int x;
};

int main() {
  int a[] = {1, 2, 3, 4, 5};
  const int *p0 = &a[0];
  const int *p1 = &a[4];
  assert(p1 - p0 == 4);
  assert(p0 - p1 == -4);
  assert(p0 - p0 == 0);
  int m[2][3] = {};
  assert(&m[1][0] - &m[1][2] == -2);
  return 0;
}
