// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <cmath>
#include <compare>
#include <vector>

// N4950 [container.opt.reqmts]/2-4: a <=> b compares the elements with
// synth-three-way, as lexicographical_compare_three_way does, and its result
// type is synth-three-way-result<value_type>.
namespace p4_three_way_comparable_elements {
void test() {
  std::vector<int> a{1, 2};
  std::vector<int> b{1, 3};
  std::vector<int> c{1, 2, 0};
  assert((a <=> b) == std::strong_ordering::less);
  assert((b <=> a) == std::strong_ordering::greater);
  assert((a <=> a) == std::strong_ordering::equal);
  assert((a <=> c) == std::strong_ordering::less);
}
} // namespace p4_three_way_comparable_elements

namespace p4_less_than_comparable_elements {
struct Key {
  int v;
  bool operator<(const Key &o) const { return v < o.v; }
};

void test() {
  std::vector<Key> a{{1}, {2}};
  std::vector<Key> b{{1}, {3}};
  assert((a <=> b) == std::weak_ordering::less);
  assert((b <=> a) == std::weak_ordering::greater);
  assert((a <=> a) == std::weak_ordering::equivalent);
  assert(a < b && b > a && a <= a && a >= a);
}
} // namespace p4_less_than_comparable_elements

namespace p4_user_three_way_elements {
struct Version {
  int major;
  std::strong_ordering operator<=>(const Version &o) const {
    if (major < o.major) {
      return std::strong_ordering::less;
    }
    if (major > o.major) {
      return std::strong_ordering::greater;
    }
    return std::strong_ordering::equal;
  }
  bool operator==(const Version &o) const { return major == o.major; }
};

void test() {
  std::vector<Version> a{{1}, {2}};
  std::vector<Version> b{{1}, {3}};
  assert((a <=> b) == std::strong_ordering::less);
  assert(a != b && a < b && b > a);
}
} // namespace p4_user_three_way_elements

namespace p4_partially_ordered_elements {
void test() {
  std::vector<double> a{NAN, 1.0};
  std::vector<double> b{NAN, 2.0};
  assert((a <=> b) == std::partial_ordering::unordered);
  assert(!(a < b) && !(a > b) && !(a <= b) && !(a >= b));
}
} // namespace p4_partially_ordered_elements

namespace p4_nested_vectors {
void test() {
  std::vector<std::vector<int>> a{{1}, {2}};
  std::vector<std::vector<int>> b{{1}, {2, 0}};
  assert((a <=> b) == std::strong_ordering::less);
  assert(a < b && a != b);
}
} // namespace p4_nested_vectors

int main() {
  p4_three_way_comparable_elements::test();
  p4_less_than_comparable_elements::test();
  p4_user_three_way_elements::test();
  p4_partially_ordered_elements::test();
  p4_nested_vectors::test();
  return 0;
}
