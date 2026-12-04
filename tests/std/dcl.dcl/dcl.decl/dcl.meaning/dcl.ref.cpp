// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <utility>

// N4950 [dcl.ref]/1: a reference is an alias of the object it is bound to:
// an assignment to it assigns to that object, and its address is the address
// of that object.
namespace p1_reference_is_an_alias {
void test() {
  int x = 1;
  int y = 2;
  int &alias = x;
  alias = y;
  assert(x == 2);
  assert(&alias == &x);
  y = 9;
  assert(alias == 2);
}
} // namespace p1_reference_is_an_alias

// N4950 [dcl.ref]/1: a reference to a pointer is an alias of the pointer
// object, not of what it points to.
namespace p1_reference_to_pointer {
void test() {
  int x = 1;
  int y = 2;
  int *pointer = &x;
  int *&alias = pointer;
  alias = &y;
  assert(pointer == &y);
  *alias = 7;
  assert(y == 7);
  assert(x == 1);
}
} // namespace p1_reference_to_pointer

// N4950 [dcl.ref]/6: an lvalue reference to any reference type, and an rvalue
// reference to an lvalue reference type, is an lvalue reference.
namespace p6_reference_collapsing {
template <typename T> void assign_through(T &&target, int value) {
  target = value;
}

template <typename T> int &as_lvalue_reference(T &target) { return target; }

using IntRef = int &;
using IntRvalueRef = int &&;

void test() {
  int x = 1;
  assign_through(x, 5);
  assert(x == 5);

  IntRef &lvalue_of_lvalue = x;
  IntRef &&rvalue_of_lvalue = x;
  IntRvalueRef &lvalue_of_rvalue = x;
  lvalue_of_lvalue = 6;
  assert(x == 6);
  rvalue_of_lvalue = 7;
  assert(x == 7);
  lvalue_of_rvalue = 8;
  assert(x == 8);
  assert(&lvalue_of_lvalue == &x);
  assert(&rvalue_of_lvalue == &x);
  assert(&lvalue_of_rvalue == &x);

  as_lvalue_reference<IntRef>(x) = 9;
  assert(x == 9);
}
} // namespace p6_reference_collapsing

// N4950 [dcl.ref]/6: an rvalue reference to an rvalue reference type is an
// rvalue reference, and binds to an rvalue.
namespace p6_rvalue_of_rvalue_reference {
using IntRvalueRef = int &&;

int take(IntRvalueRef &&value) { return value; }

void test() {
  int x = 4;
  assert(take(std::move(x)) == 4);
  assert(take(11) == 11);
}
} // namespace p6_rvalue_of_rvalue_reference

int main() {
  p1_reference_is_an_alias::test();
  p1_reference_to_pointer::test();
  p6_reference_collapsing::test();
  p6_rvalue_of_rvalue_reference::test();
  return 0;
}
