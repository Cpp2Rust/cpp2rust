// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>

// N4950 [cmp.weakord]/1: weak_ordering has the values less, equivalent and
// greater, each a static data member.
namespace p1_valid_values {
void test() {
  const std::weak_ordering &less = std::weak_ordering::less;
  const std::weak_ordering &greater = std::weak_ordering::greater;
  assert(&less == &std::weak_ordering::less);
  assert(&less != &greater);
  assert(std::weak_ordering::equivalent == std::weak_ordering::equivalent);
  assert(!(std::weak_ordering::less == std::weak_ordering::greater));
}
} // namespace p1_valid_values

// N4950 [cmp.weakord]/2: the conversion to partial_ordering keeps the value.
namespace p2_conversion_to_partial_ordering {
void test() {
  std::partial_ordering less = std::weak_ordering::less;
  std::partial_ordering equivalent = std::weak_ordering::equivalent;
  std::partial_ordering greater = std::weak_ordering::greater;
  assert(less == std::partial_ordering::less);
  assert(equivalent == std::partial_ordering::equivalent);
  assert(greater == std::partial_ordering::greater);
}
} // namespace p2_conversion_to_partial_ordering

// N4950 [cmp.weakord]/3: operator@(v, 0) returns v.value @ 0.
namespace p3_compare_with_literal_zero {
void test() {
  std::weak_ordering less = std::weak_ordering::less;
  std::weak_ordering equivalent = std::weak_ordering::equivalent;
  std::weak_ordering greater = std::weak_ordering::greater;
  assert(less < 0 && less <= 0 && !(less == 0) && !(less > 0) && !(less >= 0));
  assert(equivalent == 0 && equivalent <= 0 && equivalent >= 0);
  assert(!(equivalent < 0) && !(equivalent > 0));
  assert(greater > 0 && greater >= 0 && !(greater == 0) && !(greater < 0));
  assert(greater != 0);
}
} // namespace p3_compare_with_literal_zero

int main() {
  p1_valid_values::test();
  p2_conversion_to_partial_ordering::test();
  p3_compare_with_literal_zero::test();
  return 0;
}
