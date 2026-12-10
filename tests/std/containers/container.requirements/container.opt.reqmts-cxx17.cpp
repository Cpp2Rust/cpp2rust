// ADDITIONAL_COMPILE_FLAGS: -std=c++17
#include <cassert>
#include <cmath>
#include <vector>

// C++17 [container.requirements.general] Tables 83 and 85: a == b compares
// the sizes and the elements with ==, a < b is lexicographical_compare with
// <, a > b is b < a, a <= b is !(a > b), and a >= b is !(a < b).
namespace equality {
void test() {
  std::vector<int> a{1, 2};
  std::vector<int> b{1, 2};
  std::vector<int> c{1, 2, 3};
  assert(a == b && !(a != b));
  assert(a != c && !(a == c));
}
} // namespace equality

namespace ordering {
struct Key {
  int v;
  bool operator<(const Key &o) const { return v < o.v; }
};

void test() {
  std::vector<Key> a{{1}, {2}};
  std::vector<Key> b{{1}, {3}};
  std::vector<Key> c{{1}, {2}, {0}};
  assert(a < b && !(b < a) && a < c);
  assert(b > a && !(a > b));
  assert(a <= a && a <= b && !(b <= a));
  assert(a >= a && b >= a && !(a >= b));
}
} // namespace ordering

namespace ordering_unordered_elements {
void test() {
  std::vector<double> a{NAN, 1.0};
  std::vector<double> b{NAN, 2.0};
  assert(a < b && b > a && a <= b && !(a >= b));
}
} // namespace ordering_unordered_elements

int main() {
  equality::test();
  ordering::test();
  ordering_unordered_elements::test();
  return 0;
}
