#include <cassert>
#include <utility>

// N4950 [class.conv.ctor]/1: A constructor that is not explicit (9.2.3)
// specifies a conversion from the types of its parameters (if any) to the type
// of its class.
namespace p1_template_constructor_from_own_type {
struct Probe {
  int value;
  Probe(int v) : value(v) {}
  template <class U> Probe(U &u) : value(u.value + 1) {}
};

void test() {
  Probe probe(22);
  Probe converted(probe);
  assert(converted.value == 23);
}
} // namespace p1_template_constructor_from_own_type

// N4950 [class.conv.ctor]/1: a constructor that is not explicit converts its
// argument implicitly, in copy-initialization and in the constructor of a
// pair from a pair of convertible types.
namespace p1_implicit_conversion_by_constructor {
struct Meters {
  int value;
  Meters(int v) : value(v) {}
};

void test() {
  Meters m = 5;
  assert(m.value == 5);
  std::pair<int, int> source{3, 4};
  std::pair<Meters, long> copied(source);
  assert(copied.first.value == 3 && copied.second == 4);
  std::pair<Meters, long> moved(std::pair<int, int>{6, 7});
  assert(moved.first.value == 6 && moved.second == 7);
}
} // namespace p1_implicit_conversion_by_constructor

// N4950 [class.conv.ctor]/2: an explicit constructor constructs objects just
// like a non-explicit one, but only where direct-initialization or a cast is
// used explicitly.
namespace p2_explicit_constructor {
struct Celsius {
  int degrees;
  explicit Celsius(int d) : degrees(d) {}
};

void test() {
  Celsius direct(3);
  assert(direct.degrees == 3);
  Celsius cast = static_cast<Celsius>(4);
  assert(cast.degrees == 4);
  std::pair<Celsius, int> converted(std::pair<int, int>{5, 6});
  assert(converted.first.degrees == 5 && converted.second == 6);
}
} // namespace p2_explicit_constructor

// N4950 [class.conv.ctor]/2, [class.conv.fct]/2: for the same source, direct-
// initialization picks an explicit constructor of the target, while
// copy-initialization, where explicit constructors are not candidates, uses a
// conversion function of the source.
namespace p2_explicit_constructor_and_conversion_function {
struct Target;

struct Source {
  int value;
  operator Target() const;
};

struct Target {
  int from;
  explicit Target(const Source &) : from(1) {}
  Target(int f) : from(f) {}
};

Source::operator Target() const { return Target(2); }

void test() {
  Source source{0};
  Target direct(source);
  assert(direct.from == 1);
  Target copied = source;
  assert(copied.from == 2);
}
} // namespace p2_explicit_constructor_and_conversion_function

int main() {
  p1_template_constructor_from_own_type::test();
  p1_implicit_conversion_by_constructor::test();
  p2_explicit_constructor::test();
  p2_explicit_constructor_and_conversion_function::test();
  return 0;
}
