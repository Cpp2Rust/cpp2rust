// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [expr.cond]/7.4: if one or both of the second and third operands have
// pointer-to-member type, they are brought to their composite pointer type.
namespace p7_4_pointer_to_member_and_null {
struct HasTwoInts {
  int first;
  int second;
};

static int HasTwoInts::*second_or_null(bool choose_second) {
  return choose_second ? &HasTwoInts::second : nullptr;
}

void test() {
  HasTwoInts obj{3, 4};
  assert(second_or_null(false) == nullptr);
  assert(second_or_null(true) == &HasTwoInts::second);
  assert(obj.*second_or_null(true) == 4);
}
} // namespace p7_4_pointer_to_member_and_null

// N4950 [expr.cond]/7.1: if the second and third operands have the same type,
// the result is of that type and the result object is initialized using the
// selected operand.
namespace p7_1_class_prvalue_operands {
int constructed = 0;

struct S {
  int value;
  S(int v) : value(v) { ++constructed; }
  S(const S &other) : value(other.value + 100) { ++constructed; }
};

S make(int v) { return S(v); }

S pick(bool first) { return first ? S(1) : make(2); }

int read(const S &s) { return s.value; }

struct Holder {
  S held;
  Holder(bool first) : held(first ? make(3) : S(4)) {}
};

void test() {
  bool yes = true;
  bool no = false;

  S from_constructors = yes ? S(5) : S(6);
  assert(from_constructors.value == 5);

  S from_call = no ? S(7) : make(8);
  assert(from_call.value == 8);

  S nested = no ? S(9) : (yes ? make(10) : S(11));
  assert(nested.value == 10);

  S parenthesized = (yes ? S(12) : make(13));
  assert(parenthesized.value == 12);

  S converted = no ? S(14) : 15;
  assert(converted.value == 15);

  assert(pick(true).value == 1);
  assert(pick(false).value == 2);

  assert(Holder(true).held.value == 3);
  assert(Holder(false).held.value == 4);

  assert(read(no ? S(16) : make(17)) == 17);
  assert((yes ? make(18) : S(19)).value == 18);

  S *allocated = new S(no ? S(20) : S(21));
  assert(allocated->value == 21);
  delete allocated;

  assert(constructed == 12);
}
} // namespace p7_1_class_prvalue_operands

int main() {
  p7_4_pointer_to_member_and_null::test();
  p7_1_class_prvalue_operands::test();
  return 0;
}
