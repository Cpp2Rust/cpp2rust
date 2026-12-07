#include <assert.h>

#include "s.h"

int main() {
  S s(1);
  assert(s.get() == 1);
  s.set(4);
  assert(s.get() == 4);
  assert(s.add(2) == 6);

  M m(2);
  M n(static_cast<M &&>(m));
  assert(n.v == 2);
  M c(n);
  assert(c.v == 3);
  assert(move_m(5) == 5);

  D d;
  assert(d.n == 0 && d.p == nullptr);

  Derived derived(3);
  Base *base = &derived;
  assert(base->apply(5) == 15);

  Pair pair{7, 3};
  assert(pair_sum(&pair) == 10);
  assert(pair_diff(&pair) == 4);
  return 0;
}
