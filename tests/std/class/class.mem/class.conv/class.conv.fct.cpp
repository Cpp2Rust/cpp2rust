#include <cassert>
#include <utility>

// N4950 [class.conv.fct]/2: A conversion function shall have no non-object
// parameters and shall be a non-static member function of a class or class
// template X; it specifies a conversion from X to the type specified by the
// conversion-type-id
namespace p2_non_const_conversion_function {
struct Gauge {
  long value;
  operator long() { return ++value; }
};

void test() {
  Gauge gauge{20};
  long converted = gauge;
  assert(converted == 21);
  assert(gauge.value == 21);
}
} // namespace p2_non_const_conversion_function

// N4950 [class.conv.fct]/2: a conversion function is used implicitly, also
// where a pair converts its members.
namespace p2_implicit_conversion_function {
struct Ratio {
  int numerator;
  int denominator;
  operator int() const { return numerator / denominator; }
};

void test() {
  Ratio ratio{9, 3};
  int value = ratio;
  assert(value == 3);
  std::pair<Ratio, Ratio> source{{8, 2}, {6, 3}};
  std::pair<int, long> converted(source);
  assert(converted.first == 4 && converted.second == 2);
}
} // namespace p2_implicit_conversion_function

// N4950 [class.conv.fct]/2: an explicit conversion function is only used in
// direct-initialization, a cast or a contextual conversion to bool.
namespace p2_explicit_conversion_function {
struct Flag {
  int value;
  explicit operator bool() const { return value != 0; }
};

void test() {
  Flag on{1};
  Flag off{0};
  assert(on);
  assert(!off);
  bool cast = static_cast<bool>(on);
  assert(cast);
}
} // namespace p2_explicit_conversion_function

// N4950 [class.conv.fct]/2: a conversion function to a class type specifies a
// conversion from X to that class type.
namespace p2_conversion_function_to_class {
struct Celsius {
  int degrees;
  Celsius(int d) : degrees(d) {}
  Celsius(const Celsius &other) : degrees(other.degrees + 100) {}
};

struct Kelvin {
  int degrees;
  operator Celsius() const { return Celsius(degrees - 273); }
};

void test() {
  Kelvin kelvin{300};
  Celsius celsius = kelvin;
  assert(celsius.degrees == 27);
}
} // namespace p2_conversion_function_to_class

// N4950 [class.conv.fct]/1, [dcl.init.ref]/5.1.2: a conversion function to an
// lvalue reference returns a reference that a reference binds to directly.
namespace p1_conversion_function_to_reference {
struct Holder {
  int value;
  operator int &() { return value; }
};

void test() {
  Holder holder{1};
  int &ref = holder;
  ref = 5;
  assert(holder.value == 5);
}
} // namespace p1_conversion_function_to_reference

int main() {
  p2_non_const_conversion_function::test();
  p2_implicit_conversion_function::test();
  p2_explicit_conversion_function::test();
  p2_conversion_function_to_class::test();
  p1_conversion_function_to_reference::test();
  return 0;
}
