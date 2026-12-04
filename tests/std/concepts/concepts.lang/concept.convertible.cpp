// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <concepts>
#include <utility>

// N4950 [concept.convertible]/1: convertible_to<From, To> holds when a From is
// implicitly converted to a To, by a non-explicit constructor of To or a
// non-explicit conversion function of From; an explicit one does not count.
namespace p1_convertible_to {
struct Meters {
  int value;
  Meters(int v) : value(v) {}
};

struct Celsius {
  int degrees;
  explicit Celsius(int d) : degrees(d) {}
};

struct Ratio {
  int numerator;
  int denominator;
  operator int() const { return numerator / denominator; }
};

static_assert(std::convertible_to<int, Meters>);
static_assert(!std::convertible_to<int, Celsius>);
static_assert(std::convertible_to<const Ratio &, int>);

Meters to_meters(Meters meters) { return meters; }

void test() {
  Meters meters = to_meters(7);
  assert(meters.value == 7);
  Ratio ratio{8, 4};
  int value = ratio;
  assert(value == 2);
  std::pair<Meters, int> converted = std::pair<int, Ratio>{3, {10, 5}};
  assert(converted.first.value == 3 && converted.second == 2);
}
} // namespace p1_convertible_to

// N4950 [conv.prom]/1, [conv.integral]/1: an arithmetic type converts to
// another implicitly, by promotion or by an integral conversion.
namespace p1_arithmetic_conversion {
void test() {
  std::pair<int, short> source{1, 2};
  std::pair<long, int> converted = source;
  assert(converted.first == 1 && converted.second == 2);
  std::pair<bool, double> flags = std::pair<int, int>{3, 4};
  assert(flags.first && flags.second == 4.0);
}
} // namespace p1_arithmetic_conversion

int main() {
  p1_convertible_to::test();
  p1_arithmetic_conversion::test();
  return 0;
}
