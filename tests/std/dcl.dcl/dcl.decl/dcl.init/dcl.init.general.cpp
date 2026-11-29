// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [dcl.init.general]/6.1: zero-initializing a scalar converts the
// integer literal 0 to its type; for a pointer to member that is the null
// member pointer value.
namespace p6_1_zero_initialized_pointer_to_member {
struct HasTwoInts {
  int first;
  int second;
};

struct HoldsSelector {
  int HasTwoInts::*selector;
};

static int HasTwoInts::*static_pm;

void test() {
  assert(static_pm == nullptr);
  assert(static_pm != &HasTwoInts::first);
  int HasTwoInts::*value_initialized{};
  assert(value_initialized == nullptr);
  assert(value_initialized != &HasTwoInts::first);
  HoldsSelector holder{};
  assert(holder.selector == nullptr);
  assert(holder.selector != &HasTwoInts::first);
}
} // namespace p6_1_zero_initialized_pointer_to_member

// N4950 [dcl.init.general]/6.1: a zero-initialized scalar is the integer
// literal 0 converted to its type.
namespace p6_1_zero_initialized_scalars {
enum class Color { red = 1, green };

static int static_int;
static double static_double;
static bool static_bool;
static char static_char;
static int *static_pointer;
static Color static_enum;
static void (*static_function_pointer)();
thread_local long thread_local_long;

int next_count() {
  static int counter;
  return ++counter;
}

void test() {
  assert(static_int == 0);
  assert(static_double == 0.0);
  assert(!static_bool);
  assert(static_char == '\0');
  assert(static_pointer == nullptr);
  assert(static_enum == Color(0));
  assert(static_enum != Color::red);
  assert(static_function_pointer == nullptr);
  assert(thread_local_long == 0);
  assert(next_count() == 1);
  assert(next_count() == 2);

  int value_int{};
  double value_double = double();
  int *value_pointer{};
  assert(value_int == 0);
  assert(value_double == 0.0);
  assert(value_pointer == nullptr);

  int *heap_int = new int();
  assert(*heap_int == 0);
  delete heap_int;
}
} // namespace p6_1_zero_initialized_scalars

// N4950 [dcl.init.general]/6.2: zero-initializing a class zero-initializes
// each non-static data member.
namespace p6_2_zero_initialized_class {
struct Inner {
  int number;
  double real;
  int *pointer;
};

struct Outer {
  char letter;
  Inner inner;
  int numbers[3];
  Inner inners[2];
};

static Outer static_outer;

void check(const Outer &outer) {
  assert(outer.letter == '\0');
  assert(outer.inner.number == 0);
  assert(outer.inner.real == 0.0);
  assert(outer.inner.pointer == nullptr);
  for (int i = 0; i < 3; ++i) {
    assert(outer.numbers[i] == 0);
  }
  for (int i = 0; i < 2; ++i) {
    assert(outer.inners[i].number == 0);
    assert(outer.inners[i].real == 0.0);
    assert(outer.inners[i].pointer == nullptr);
  }
}

void test() {
  check(static_outer);
  Outer value_outer = Outer();
  check(value_outer);
  Outer *heap_outer = new Outer();
  check(*heap_outer);
  delete heap_outer;
}
} // namespace p6_2_zero_initialized_class

// N4950 [dcl.init.general]/6.2: the padding bits of a zero-initialized class
// are zero bits.
namespace p6_2_zero_initialized_padding {
struct Padded {
  char letter;
  int number;
};

struct TailPadded {
  int number;
  char letter;
};

struct HoldsPadded {
  char letter;
  Padded inner;
  short small;
};

static Padded static_padded;
static TailPadded static_tail_padded;
static HoldsPadded static_holds_padded;
static Padded static_padded_array[2];

void check_zero_bytes(const unsigned char *bytes, unsigned long size) {
  for (unsigned long i = 0; i < size; ++i) {
    assert(bytes[i] == 0);
  }
}

void test() {
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&static_padded),
                   sizeof(Padded));
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&static_tail_padded),
                   sizeof(TailPadded));
  check_zero_bytes(
      reinterpret_cast<const unsigned char *>(&static_holds_padded),
      sizeof(HoldsPadded));
  check_zero_bytes(
      reinterpret_cast<const unsigned char *>(&static_padded_array),
      sizeof(static_padded_array));

  Padded value_padded = Padded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&value_padded),
                   sizeof(Padded));
  HoldsPadded value_holds_padded = HoldsPadded();
  check_zero_bytes(
      reinterpret_cast<const unsigned char *>(&value_holds_padded),
      sizeof(HoldsPadded));

  Padded *heap_padded = new Padded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(heap_padded),
                   sizeof(Padded));
  delete heap_padded;
  TailPadded *heap_tail_padded = new TailPadded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(heap_tail_padded),
                   sizeof(TailPadded));
  delete heap_tail_padded;
}
} // namespace p6_2_zero_initialized_padding

// N4950 [dcl.init.general]/6.3: zero-initializing a union zero-initializes its
// first non-static named data member.
namespace p6_3_zero_initialized_union {
union Number {
  int integer;
  char bytes[8];
};

static Number static_number;

void test() {
  assert(static_number.integer == 0);
  Number value_number = Number();
  assert(value_number.integer == 0);
}
} // namespace p6_3_zero_initialized_union

// N4950 [dcl.init.general]/6.4: zero-initializing an array zero-initializes
// each element.
namespace p6_4_zero_initialized_array {
struct Pair {
  int first;
  int second;
};

static int static_numbers[4];
static int static_matrix[2][3];
static Pair static_pairs[2];

void test() {
  for (int i = 0; i < 4; ++i) {
    assert(static_numbers[i] == 0);
  }
  for (int i = 0; i < 2; ++i) {
    for (int j = 0; j < 3; ++j) {
      assert(static_matrix[i][j] == 0);
    }
  }
  for (int i = 0; i < 2; ++i) {
    assert(static_pairs[i].first == 0);
    assert(static_pairs[i].second == 0);
  }
  int *heap_numbers = new int[3]();
  for (int i = 0; i < 3; ++i) {
    assert(heap_numbers[i] == 0);
  }
  delete[] heap_numbers;
}
} // namespace p6_4_zero_initialized_array

// N4950 [dcl.init.general]/9.1.2: value-initializing a class whose default
// constructor is not user-provided zero-initializes the object, then
// default-initializes it if the default constructor is non-trivial.
namespace p9_1_2_zero_then_default_initialized {
struct WithDefaultMember {
  int zeroed;
  int five = 5;
};

struct LeavesMemberAlone {
  LeavesMemberAlone() {}
  int untouched;
};

struct HoldsLeavesMemberAlone {
  int number;
  LeavesMemberAlone member;
};

void test() {
  WithDefaultMember value = WithDefaultMember();
  assert(value.zeroed == 0);
  assert(value.five == 5);
  WithDefaultMember *heap = new WithDefaultMember();
  assert(heap->zeroed == 0);
  assert(heap->five == 5);
  delete heap;

  HoldsLeavesMemberAlone holder = HoldsLeavesMemberAlone();
  assert(holder.number == 0);
  assert(holder.member.untouched == 0);
  HoldsLeavesMemberAlone *heap_holder = new HoldsLeavesMemberAlone();
  assert(heap_holder->number == 0);
  assert(heap_holder->member.untouched == 0);
  delete heap_holder;
}
} // namespace p9_1_2_zero_then_default_initialized

int main() {
  p6_1_zero_initialized_pointer_to_member::test();
  p6_1_zero_initialized_scalars::test();
  p6_2_zero_initialized_class::test();
  p6_2_zero_initialized_padding::test();
  p6_3_zero_initialized_union::test();
  p6_4_zero_initialized_array::test();
  p9_1_2_zero_then_default_initialized::test();
  return 0;
}
