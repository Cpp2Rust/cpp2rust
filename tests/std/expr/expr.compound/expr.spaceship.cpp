// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>

// N4950 [expr.spaceship]/4.1: for operands of integral type, the result is of
// type std::strong_ordering.
namespace p4_1_integral_operands {
void test() {
  int small = 3;
  int large = 7;
  std::strong_ordering order = small <=> large;
  assert(order < 0);
  assert((large <=> small) > 0);
  assert((small <=> small) == 0);
  assert((small <=> large) == std::strong_ordering::less);
  assert((large <=> small) == std::strong_ordering::greater);
  assert((small <=> small) == std::strong_ordering::equal);

  unsigned low = 1;
  unsigned high = 4000000000u;
  assert((low <=> high) < 0);
  assert((high <=> low) > 0);

  long long negative = -5;
  long long positive = 5;
  assert((negative <=> positive) < 0);
}
} // namespace p4_1_integral_operands

// N4950 [expr.spaceship]/4.3: for operands of floating-point type, the result
// is of type std::partial_ordering, and is unordered if either is a NaN.
namespace p4_3_floating_point_operands {
void test() {
  double small = 1.5;
  double large = 2.5;
  std::partial_ordering order = small <=> large;
  assert(order < 0);
  assert((large <=> small) > 0);
  assert((small <=> small) == 0);
  assert((small <=> large) == std::partial_ordering::less);

  double zero = 0.0;
  double nan = zero / zero;
  std::partial_ordering unordered = nan <=> small;
  assert(unordered == std::partial_ordering::unordered);
  assert(!(unordered < 0) && !(unordered > 0) && !(unordered == 0));
  assert((nan <=> nan) == std::partial_ordering::unordered);
}
} // namespace p4_3_floating_point_operands

// N4950 [expr.spaceship]/6: for operands of pointer type, the result is of
// type std::strong_ordering and orders pointers into the same array by their
// positions.
namespace p6_pointer_operands {
void test() {
  int values[3] = {10, 20, 30};
  int *first = &values[0];
  int *last = &values[2];
  std::strong_ordering order = first <=> last;
  assert(order < 0);
  assert((last <=> first) > 0);
  assert((first <=> first) == 0);
}
} // namespace p6_pointer_operands

// N4950 [expr.spaceship]/1: the result is a prvalue that can be converted to
// a weaker comparison category.
namespace p1_result_converts_to_weaker_category {
std::weak_ordering as_weak(int lhs, int rhs) { return lhs <=> rhs; }

std::partial_ordering as_partial(int lhs, int rhs) { return lhs <=> rhs; }

void test() {
  assert(as_weak(1, 2) < 0);
  assert(as_weak(2, 2) == 0);
  assert(as_partial(3, 2) > 0);
  assert(as_partial(2, 2) == std::partial_ordering::equivalent);
}
} // namespace p1_result_converts_to_weaker_category

int main() {
  p4_1_integral_operands::test();
  p4_3_floating_point_operands::test();
  p6_pointer_operands::test();
  p1_result_converts_to_weaker_category::test();
  return 0;
}
