#include <cassert>
#include <utility>

int identity(int x) { return x; }

void swap_by_ptr(int *a, int *b) {
  int tmp = *a;
  *a = *b;
  *b = tmp;
}

void swap_by_ref(int &a, int &b) {
  int tmp = a;
  a = b;
  b = tmp;
}

// Two different variables are borrowed, and anything else is referred to.
void swap_scalars() {
  int a = 1, b = 2;
  std::swap(a, b);
  assert(a == 2 && b == 1);
  std::swap(a, a);
  assert(a == 2);
  int *p = &a, *q = &b;
  std::swap(p, q);
  std::swap(*p, *q);
  assert(*p == 2 && a == 1);
  auto captured = [&] { std::swap(a, b); };
  captured();
  assert(a == 2 && b == 1);
  int array[3] = {5, 6, 7};
  std::swap(array[0], array[2]);
  std::swap(array[1], a);
  assert(array[0] == 7 && array[1] == 2 && array[2] == 5 && a == 6);
}

int main() {
  int local = 0;
  int a = 1;
  int b = 2;
  int c = identity(local);
  int *p = &a;
  p = &(b);
  p = &a;
  swap_by_ptr(p, &b);
  swap_by_ref(a, c);
  assert(c == 2);
  swap_scalars();
  return 0;
}
