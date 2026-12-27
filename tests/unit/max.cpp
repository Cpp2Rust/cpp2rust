#include <algorithm>
#include <array>
#include <cassert>
#include <cstddef>
#include <utility>

static int calls = 0;
static int xs[2] = {1, 2};

std::size_t size_of(int i) {
  ++calls;
  return i * 3;
}

int &pick(int i) {
  ++calls;
  return xs[i];
}

struct Bag {
  int n;
  Bag(int n) : n(n) {}
  Bag(const Bag &o) : n(o.n) { ++calls; }
};

bool operator<(const Bag &a, const Bag &b) { return a.n < b.n; }

Bag make(int n) { return Bag(n); }

// Scalars are compared by value, unless the reference is kept.
int clamp(int x, int lo, int hi) { return std::min(std::max(x, lo), hi); }

const int &larger(const int &a, const int &b) { return std::max(a, b); }

void max_references() {
  int a = 1, b = 2;
  const int &r = std::max(a, b);
  b = 9;
  assert(r == 9);
  const int *p = &std::min(a, b);
  a = -4;
  assert(*p == -4 && &larger(a, b) == &b);
  int i = 0;
  assert(std::max(i++, 5) == 5 && i == 1);
}

int less_calls = 0;

struct Reversed {
  int n;
  bool operator<(const Reversed &o) const {
    ++less_calls;
    return n > o.n;
  }
  bool operator==(const Reversed &o) const { return n == o.n; }
};

enum class Level { kLow, kHigh };

// The elements are compared with their operator<.
void max_arrays() {
  std::array<Reversed, 2> a{Reversed{1}, Reversed{2}};
  std::array<Reversed, 2> b{Reversed{1}, Reversed{3}};
  std::array<Reversed, 2> largest = std::max(a, b);
  assert(largest[1].n == 2 && less_calls == 4);
  assert(std::min(a, b)[1].n == 3);
  std::array<int, 2> c{1, 5}, d{1, 7};
  assert(std::max(c, d)[1] == 7 && std::min(c, d)[1] == 5);
  assert(b < a && a > b && b <= a && a >= b && a != b && !(a == b));
  std::pair<Reversed, int> e(Reversed{1}, 1), f(Reversed{2}, 0);
  assert(std::max(e, f).first.n == 1 && f < e && e != f);
  Level low = Level::kLow, high = Level::kHigh;
  assert(std::max(low, high) == Level::kHigh);
}

int main() {
  int x1 = 1, x2 = 2, x3 = 10, x4 = 20;
  int *p1 = &x1, *p2 = &x2;
  int r1 = std::max(x1, x2);
  int r2 = std::min(x3, x4);
  int r3 = std::max(*p1, x2);
  int r4 = std::min(*p2, x3);
  int r5 = std::max(30, 40);
  assert(r1 + r2 + r3 + r4 + r5 == 56);
  int values[] = {1, 7, 7, 3};
  int *max = std::max_element(values, values + 4);
  assert(max == values + 1);

  // Each argument is evaluated once, and none is copied.
  assert(std::max(pick(0), pick(1)) == 2 && calls == 2);
  assert(std::min(pick(1), pick(0)) == 1 && calls == 4);
  calls = 0;
  assert(std::max(make(1), make(2)).n == 2 &&
         std::min(make(1), make(2)).n == 1);
  assert(calls == 0);

  // A temporary converted to the type of a parameter that the rule takes a
  // pointer to.
  std::size_t largest = 0;
  for (int i = 0; i < 3; ++i)
    largest = std::max<std::size_t>(largest, size_of(i));
  assert(largest == 6 && calls == 3);
  assert(clamp(7, 0, 5) == 5 && clamp(-3, 0, 5) == 0);
  max_references();
  max_arrays();
  return 0;
}
