// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <cassert>
#include <compare>

// N4950 [cmp.strongord]/4: Returns: v.value @ 0 for operator@.
namespace p4_compare_with_literal_zero {
int less_than_zero(std::strong_ordering o) { return o < 0; }

void test() {
  std::strong_ordering o = 1 <=> 2;
  int a = o < 0;
  assert(a == 1);
  assert(less_than_zero(o) == 1);
  assert(static_cast<int>(o < 0) == 1);
  long d = o > 0;
  assert(d == 0);
}
} // namespace p4_compare_with_literal_zero

// N4950 [cmp.strongord]/2: the conversion to partial_ordering keeps the
// value, and equal converts to equivalent.
namespace p2_conversion_to_partial_ordering {
void test() {
  std::partial_ordering less = std::strong_ordering::less;
  std::partial_ordering equal = std::strong_ordering::equal;
  std::partial_ordering greater = std::strong_ordering::greater;
  assert(less == std::partial_ordering::less);
  assert(equal == std::partial_ordering::equivalent);
  assert(greater == std::partial_ordering::greater);
}
} // namespace p2_conversion_to_partial_ordering

// N4950 [cmp.strongord]/3: the conversion to weak_ordering keeps the value,
// and equal converts to equivalent.
namespace p3_conversion_to_weak_ordering {
void test() {
  std::weak_ordering less = std::strong_ordering::less;
  std::weak_ordering equal = std::strong_ordering::equal;
  std::weak_ordering greater = std::strong_ordering::greater;
  assert(less == std::weak_ordering::less);
  assert(equal == std::weak_ordering::equivalent);
  assert(greater == std::weak_ordering::greater);
}
} // namespace p3_conversion_to_weak_ordering

// N4950 [cmp.strongord]/1: equal and equivalent are different members with
// the same value.
namespace p1_equal_and_equivalent {
void test() {
  assert(std::strong_ordering::equal == std::strong_ordering::equivalent);
  assert(&std::strong_ordering::equal != &std::strong_ordering::equivalent);
  assert(!(std::strong_ordering::less == std::strong_ordering::greater));
}
} // namespace p1_equal_and_equivalent

int main() {
  p4_compare_with_literal_zero::test();
  p2_conversion_to_partial_ordering::test();
  p3_conversion_to_weak_ordering::test();
  p1_equal_and_equivalent::test();
  return 0;
}
