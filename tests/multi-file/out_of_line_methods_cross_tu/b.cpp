#include "s.h"

S::S(int x) : v(x) {}

S::~S() {}

void S::set(int x) { v = x; }

int S::add(int x) {
  v += x;
  return v;
}

M::M(int x) : v(x) {}

M::M(M &&) = default;

M::M(const M &o) : v(o.v + 1) {}

D::D() {}

D::~D() {}

int move_m(int x) {
  M m(x);
  M n(static_cast<M &&>(m));
  return n.v;
}

Derived::Derived(int factor) : factor(factor) {}

int Derived::apply(int x) { return factor * x; }

int pair_sum(const struct Pair *p) { return p->first + p->second; }
