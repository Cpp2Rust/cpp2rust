// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <concepts>
#include <utility>

// N4950 [concept.constructible]/1: constructible_from<T, Args...> holds when a
// T can be direct-initialized from Args, whether the constructor is explicit
// or not, and from a conversion function of the argument.
namespace p1_constructible_from {
struct Meters {
  int value;
  explicit Meters(int v) : value(v) {}
};

struct Ratio {
  int numerator;
  int denominator;
  explicit operator int() const { return numerator / denominator; }
};

static_assert(std::constructible_from<Meters, int>);
static_assert(std::constructible_from<int, const Ratio &>);
static_assert(!std::constructible_from<Meters, const Ratio &>);

void test() {
  std::pair<int, Ratio> source{2, {9, 3}};
  std::pair<Meters, int> converted(source);
  assert(converted.first.value == 2 && converted.second == 3);
}
} // namespace p1_constructible_from

// N4950 [concept.copyconstructible]/1: copy_constructible<T> requires
// constructing a T from a T lvalue, a const T lvalue and a T rvalue.
namespace p1_copy_constructible {
struct NonConstCopy {
  int value;
  NonConstCopy(int v) : value(v) {}
  NonConstCopy(NonConstCopy &other) : value(other.value + 1) {}
};

static_assert(std::constructible_from<NonConstCopy, NonConstCopy &>);
static_assert(!std::constructible_from<NonConstCopy, const NonConstCopy &>);
static_assert(!std::copy_constructible<NonConstCopy>);

void test() {
  NonConstCopy original(1);
  NonConstCopy copy(original);
  assert(copy.value == 2);
}
} // namespace p1_copy_constructible

int main() {
  p1_constructible_from::test();
  p1_copy_constructible::test();
  return 0;
}
