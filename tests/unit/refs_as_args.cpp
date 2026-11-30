#include <cassert>

void more_refs(int x1, int x2, int &r1, const int &r2) {
  const int &rx1 = x1;
  int &rx2 = x2;
  const int *pr1 = &r1;
  const int *pr2 = &r2;
  const int &rpr1 = *pr1;
  const int &rpr2 = *pr2;
  const int &r = r1;
  rx2 += 1 + rx1 + rx2 + *pr1 + *pr2 + rpr1 + rpr2 + r;
  r1 = rx2;
}

struct Val {
  int x;
};

static int sum(Val a, Val b) { return a.x + b.x; }

// The callee writes a variable that an argument reads.
static int *stored;
static void store(int v) { *stored = v + 1; }
static int twice(int &a, int b) {
  a = b * 2;
  return a;
}

int main() {
  int x1 = 1;
  const int x2 = 2;
  more_refs(3, 4, x1, x2);
  assert(x1 + x2 == 21);
  Val v{5};
  int acc = sum(static_cast<Val &>(v), v);
  acc += sum(static_cast<const Val &>(v), v);
  acc += sum(static_cast<Val &&>(v), v);
  acc += sum((const Val &)v, v);
  assert(acc == 40);
  int y = 1;
  stored = &y;
  store(y);
  assert(y == 2);
  assert(twice(y, y) == 4 && y == 4);
  return 0;
}
