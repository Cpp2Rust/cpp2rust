// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>

// N4950 [cmp.partialord]/1: partial_ordering has the values less, equivalent,
// greater and unordered, each a static data member.
namespace p1_valid_values {
void test() {
  const std::partial_ordering &less = std::partial_ordering::less;
  const std::partial_ordering &unordered = std::partial_ordering::unordered;
  assert(&less == &std::partial_ordering::less);
  assert(&unordered == &std::partial_ordering::unordered);
  assert(&less != &unordered);
  assert(std::partial_ordering::less == std::partial_ordering::less);
  assert(std::partial_ordering::equivalent ==
         std::partial_ordering::equivalent);
  assert(!(std::partial_ordering::less == std::partial_ordering::greater));
  assert(
      !(std::partial_ordering::equivalent == std::partial_ordering::unordered));
}
} // namespace p1_valid_values

// N4950 [cmp.partialord]/3: operator@(v, 0) returns v.is_ordered and
// v.value @ 0 for the relational operators and for ==.
namespace p3_compare_with_literal_zero {
void test() {
  std::partial_ordering less = std::partial_ordering::less;
  std::partial_ordering equivalent = std::partial_ordering::equivalent;
  std::partial_ordering greater = std::partial_ordering::greater;
  assert(less < 0 && less <= 0 && !(less == 0) && !(less > 0) && !(less >= 0));
  assert(equivalent == 0 && equivalent <= 0 && equivalent >= 0);
  assert(!(equivalent < 0) && !(equivalent > 0));
  assert(greater > 0 && greater >= 0 && !(greater == 0) && !(greater < 0));
  assert(less != 0);
  assert(!(equivalent != 0));
}
} // namespace p3_compare_with_literal_zero

// N4950 [cmp.partialord]/3: an unordered value compares false with zero under
// every relational operator and under ==.
namespace p3_unordered_compares_false {
void test() {
  std::partial_ordering unordered = std::partial_ordering::unordered;
  assert(!(unordered == 0));
  assert(!(unordered < 0));
  assert(!(unordered > 0));
  assert(!(unordered <= 0));
  assert(!(unordered >= 0));
  assert(unordered != 0);
}
} // namespace p3_unordered_compares_false

int main() {
  p1_valid_values::test();
  p3_compare_with_literal_zero::test();
  p3_unordered_compares_false::test();
  return 0;
}
