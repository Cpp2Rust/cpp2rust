// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <algorithm>
#include <array>
#include <cassert>
#include <compare>

struct S {
  int v;
  std::strong_ordering operator<=>(const S &o) const {
    if (v < o.v) {
      return std::strong_ordering::less;
    }
    if (v > o.v) {
      return std::strong_ordering::greater;
    }
    return std::strong_ordering::equal;
  }
  bool operator==(const S &o) const { return v == o.v; }
};

struct Defaulted {
  int n;
  auto operator<=>(const Defaulted &) const = default;
};

struct Descending {
  int n;
  std::strong_ordering operator<=>(const Descending &o) const {
    return o.n <=> n;
  }
  bool operator==(const Descending &o) const { return n == o.n; }
};

// operator< is rewritten to operator<=>.
void min_max_three_way() {
  Defaulted a{1}, b{2};
  assert(std::max(a, b).n == 2 && std::min(a, b).n == 1);
  Descending c{1}, d{2};
  assert(std::max(c, d).n == 1 && std::min(c, d).n == 2);
  std::array<Descending, 2> e{Descending{1}, Descending{2}};
  std::array<Descending, 2> f{Descending{1}, Descending{3}};
  assert(std::max(e, f)[1].n == 2 && std::min(e, f)[1].n == 3);
}

int main() {
  S a{1}, b{2};
  assert(a < b);
  assert(b > a);
  assert(a <= b);
  assert(b >= a);
  assert(a != b);
  assert((a <=> b) == std::strong_ordering::less);
  min_max_three_way();
  return 0;
}
