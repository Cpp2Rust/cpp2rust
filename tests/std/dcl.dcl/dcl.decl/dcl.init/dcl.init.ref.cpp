// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <utility>

// N4950 [dcl.init.ref]/5.1: an lvalue reference binds directly to an lvalue
// of a reference-compatible type, including one that is less cv-qualified.
namespace p5_1_lvalue_reference_to_lvalue {
void test() {
  int x = 1;
  int &plain = x;
  const int &read_only = x;
  plain = 2;
  assert(read_only == 2);
  assert(&read_only == &x);
}
} // namespace p5_1_lvalue_reference_to_lvalue

// N4950 [dcl.init.ref]/5.3: a const lvalue reference and an rvalue reference
// bind to an rvalue, whose temporary lives as long as the reference.
namespace p5_3_reference_to_rvalue {
struct Counter {
  int count;
};

Counter make(int count) { return Counter{count}; }

void test() {
  const Counter &kept = make(3);
  Counter &&owned = make(4);
  owned.count += 1;
  assert(kept.count == 3);
  assert(owned.count == 5);

  const int &number = 7;
  int &&temporary = 8;
  temporary += 1;
  assert(number == 7);
  assert(temporary == 9);
}
} // namespace p5_3_reference_to_rvalue

// N4950 [dcl.init.ref]/5, [over.ics.rank]/3.2.3: an lvalue binds to T& rather
// than to const T&, and an rvalue to T&& rather than to const T&.
namespace p5_overloads_by_value_category {
int which(int &) { return 1; }
int which(const int &) { return 2; }
int which(int &&) { return 3; }

void test() {
  int x = 0;
  const int y = 0;
  assert(which(x) == 1);
  assert(which(y) == 2);
  assert(which(5) == 3);
  assert(which(std::move(x)) == 3);
}
} // namespace p5_overloads_by_value_category

// N4950 [dcl.init.ref]/5.4.4: an rvalue reference does not bind to an lvalue,
// so only the const lvalue reference overload takes one.
namespace p5_4_4_rvalue_reference_rejects_lvalue {
int which(const int &) { return 1; }
int which(int &&) { return 2; }

void test() {
  int x = 0;
  assert(which(x) == 1);
  assert(which(std::move(x)) == 2);
  assert(which(3) == 2);
}
} // namespace p5_4_4_rvalue_reference_rejects_lvalue

// N4950 [dcl.init.ref]/5.3: an xvalue binds to an rvalue reference without a
// copy, so the reference refers to the original object.
namespace p5_3_xvalue_binds_directly {
void test() {
  int x = 1;
  int &&moved = std::move(x);
  moved = 6;
  assert(x == 6);
  assert(&moved == &x);
}
} // namespace p5_3_xvalue_binds_directly

int main() {
  p5_1_lvalue_reference_to_lvalue::test();
  p5_3_reference_to_rvalue::test();
  p5_overloads_by_value_category::test();
  p5_4_4_rvalue_reference_rejects_lvalue::test();
  p5_3_xvalue_binds_directly::test();
  return 0;
}
