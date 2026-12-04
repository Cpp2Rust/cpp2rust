// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <compare>

// N4950 [compare.syn]: the named comparison functions test the result of a
// comparison against zero.
namespace named_comparison_functions {
void test() {
  std::partial_ordering less = std::partial_ordering::less;
  std::partial_ordering equivalent = std::partial_ordering::equivalent;
  std::partial_ordering greater = std::partial_ordering::greater;
  std::partial_ordering unordered = std::partial_ordering::unordered;
  assert(std::is_eq(equivalent) && !std::is_eq(less) && !std::is_eq(unordered));
  assert(std::is_neq(less) && std::is_neq(unordered) &&
         !std::is_neq(equivalent));
  assert(std::is_lt(less) && !std::is_lt(equivalent) && !std::is_lt(unordered));
  assert(std::is_lteq(less) && std::is_lteq(equivalent) &&
         !std::is_lteq(greater));
  assert(!std::is_lteq(unordered));
  assert(std::is_gt(greater) && !std::is_gt(equivalent) &&
         !std::is_gt(unordered));
  assert(std::is_gteq(greater) && std::is_gteq(equivalent) &&
         !std::is_gteq(less));
  assert(!std::is_gteq(unordered));
}
} // namespace named_comparison_functions

// N4950 [compare.syn]: the functions take a partial_ordering, to which the
// other categories convert.
namespace stronger_categories_convert {
void test() {
  assert(std::is_lt(std::strong_ordering::less));
  assert(std::is_eq(std::strong_ordering::equal));
  assert(std::is_gt(std::weak_ordering::greater));
  assert(std::is_lteq(1 <=> 2));
}
} // namespace stronger_categories_convert

int main() {
  named_comparison_functions::test();
  stronger_categories_convert::test();
  return 0;
}
