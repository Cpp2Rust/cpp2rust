// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <utility>

// N4950 [over.match.funcs.general]/4: for implicit object member functions, the
// type of the implicit object parameter is "lvalue reference to cv X" for
// functions declared without a ref-qualifier or with the & ref-qualifier, and
// "rvalue reference to cv X" for functions declared with the && ref-qualifier.
namespace p4_implicit_object_parameter_type {
struct Counter {
  int value = 1;

  int get() const { return value; }

  void bump() { value += 1; }

  int get_lvalue() const & { return value + 10; }

  int get_rvalue() const && { return value + 20; }

  void bump_lvalue() & { value += 2; }

  int take() && {
    int taken = value;
    value = 0;
    return taken;
  }

  int sum() const {
    return get() + get_lvalue() + std::move(*this).get_rvalue();
  }

  void bump_twice() & {
    bump();
    bump_lvalue();
  }

  int consume() && {
    bump_twice();
    return std::move(*this).take() + std::move(*this).get_rvalue();
  }
};

void test() {
  Counter counter;
  assert(counter.get() == 1);
  counter.bump();
  counter.bump_lvalue();
  assert(counter.get_lvalue() == 14);
  assert(std::move(counter).get_rvalue() == 24);
  assert(counter.sum() == 4 + 14 + 24);
  counter.bump_twice();
  assert(counter.get() == 7);
  assert(std::move(counter).consume() == 10 + 20);
  assert(counter.get() == 0);

  const Counter fixed;
  assert(fixed.get() + fixed.get_lvalue() == 1 + 11);
  assert(std::move(fixed).get_rvalue() == 21);
  assert(fixed.sum() == 1 + 11 + 21);
}
} // namespace p4_implicit_object_parameter_type

// N4950 [over.match.funcs.general]/5: for implicit object member functions
// declared without a ref-qualifier, even if the implicit object parameter is
// not const-qualified, an rvalue can be bound to the parameter.
namespace p5_rvalue_binds_to_unqualified_implicit_object_parameter {
struct Counter {
  int value = 1;

  int bump() {
    value += 1;
    return value;
  }

  int bump_moved() { return std::move(*this).bump(); }
};

Counter make() { return Counter(); }

void test() {
  assert(Counter().bump() == 2);
  assert(make().bump() == 2);
  Counter counter;
  assert(std::move(counter).bump() == 2);
  assert(counter.bump_moved() == 3);
  assert(counter.value == 3);
}
} // namespace p5_rvalue_binds_to_unqualified_implicit_object_parameter

int main() {
  p4_implicit_object_parameter_type::test();
  p5_rvalue_binds_to_unqualified_implicit_object_parameter::test();
  return 0;
}
