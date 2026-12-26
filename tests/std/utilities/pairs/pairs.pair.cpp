// ADDITIONAL_COMPILE_FLAGS: -std=c++23
// no-compile: refcount
// panic: unsafe
// This needs reference collapsing in libcc2rs
#include <cassert>
#include <memory>
#include <string>
#include <utility>
#include <vector>

// N4950 [pairs.pair]/2: the defaulted move constructor of pair moves its
// elements.
namespace p2_move_constructor {
void test() {
  std::pair<std::unique_ptr<int>, int> source(std::unique_ptr<int>(new int(1)),
                                              2);
  std::pair<std::unique_ptr<int>, int> target(std::move(source));
  assert(*target.first == 1);
  assert(target.second == 2);
  assert(source.first == nullptr);
  assert(source.second == 2);
}
} // namespace p2_move_constructor

// N4950 [pairs.pair]/12: pair(U1&& x, U2&& y) initializes first with
// std::forward<U1>(x) and second with std::forward<U2>(y).
namespace p12_forwarding_constructor {
void test() {
  std::unique_ptr<int> owner(new int(3));
  std::pair<std::unique_ptr<int>, int> moved(std::move(owner), 1);
  assert(owner.get() == nullptr);
  assert(*moved.first == 3);
  assert(moved.second == 1);

  std::string text = "abc";
  std::pair<std::string, int> moved_text(std::move(text), 2);
  assert(moved_text.first == "abc");

  const std::vector<int> values(2, 7);
  std::pair<std::vector<int>, int> copied(std::move(values), 3);
  assert(values.size() == 2);
  assert(copied.first.size() == 2 && copied.first[1] == 7);

  int referent = 5;
  std::pair<const int &, char> bound(referent, 'c');
  referent = 6;
  assert(bound.first == 6);
  assert(&bound.first == &referent);
  assert(bound.second == 'c');
}
} // namespace p12_forwarding_constructor

// N4950 [pairs.pair]/16: pair(pair<U1, U2>&& p) initializes first with
// get<0>(FWD(p)) and second with get<1>(FWD(p)).
namespace p16_converting_move_constructor {
void test() {
  std::pair<int, std::unique_ptr<int>> source(
      0, std::unique_ptr<int>(new int(81)));
  int *original = source.second.get();
  std::pair<long, std::unique_ptr<int>> converted(std::move(source));
  assert(converted.first == 0L);
  assert(converted.second.get() == original);
  assert(*converted.second == 81);
  assert(source.second.get() == nullptr);
}
} // namespace p16_converting_move_constructor

// N4950 [pairs.pair]/40: operator=(pair<U1, U2>&& p) assigns to first with
// std::forward<U1>(p.first) and to second with std::forward<U2>(p.second).
namespace p40_converting_move_assignment {
void test() {
  std::pair<int, std::unique_ptr<int>> source(4,
                                              std::unique_ptr<int>(new int(9)));
  int *original = source.second.get();
  std::pair<long, std::unique_ptr<int>> target;
  target = std::move(source);
  assert(target.first == 4L);
  assert(target.second.get() == original);
  assert(*target.second == 9);
  assert(source.second.get() == nullptr);
}
} // namespace p40_converting_move_assignment

// N4950 [over.match.oper]/3.4: The rewritten candidate set is determined as
// follows:
// (3.4.1) For the relational (7.6.9) operators, the rewritten candidates
// include all non-rewritten candidates for the expression x <=> y.
// (3.4.3) For the != operator (7.6.10), the rewritten candidates include all
// non-rewritten candidates for the expression x == y that are rewrite targets
// with first operand x (see below).
// N4950 [over.match.oper]/8: The argument list contains all of the operands of
// the operator. The best function from the set of candidate functions is
// selected according to 12.2.3 and 12.2.4.
namespace over_match_oper_p3_4_rewritten_candidates {
void test() {
  std::pair<int, int> a(1, 2);
  std::pair<int, int> b(1, 3);
  std::pair<int, int> c(2, 0);
  assert(a != b);
  assert(!(a != a));
  assert(a < b);
  assert(!(b < a));
  assert(b < c);
  assert(a <= a);
  assert(!(c <= b));
  assert(c > b);
  assert(!(a > a));
  assert(c >= a);
  assert(!(a >= b));
  bool ordered = a < b && b < c;
  assert(ordered);
}
} // namespace over_match_oper_p3_4_rewritten_candidates

// N4950 [pairs.pair]/22: operator= assigns p.first to first and p.second to
// second. A member of reference type is assigned through, and still refers to
// the same object, while a member of pointer type is given the other pointer.
namespace p22_copy_assignment_of_reference_member {
void test() {
  int x = 1;
  int y = 2;
  std::pair<int &, int> to_x{x, 0};
  std::pair<int &, int> to_y{y, 5};
  to_x = to_y;
  assert(x == 2);
  assert(&to_x.first == &x);
  assert(to_x.second == 5);
  y = 9;
  assert(to_x.first == 2);

  int u = 1;
  int v = 2;
  std::pair<int *, int> at_u{&u, 0};
  std::pair<int *, int> at_v{&v, 5};
  at_u = at_v;
  assert(u == 1);
  assert(at_u.first == &v);
}
} // namespace p22_copy_assignment_of_reference_member

// N4950 [pairs.pair]/29: the move assignment forwards p.first, which for a
// member of lvalue reference type is an lvalue, so it is assigned through.
namespace p29_move_assignment_of_reference_member {
void test() {
  int x = 1;
  int y = 2;
  std::pair<int &, int> to_x{x, 0};
  std::pair<int &, int> to_y{y, 5};
  to_x = std::move(to_y);
  assert(x == 2);
  assert(y == 2);
  assert(&to_x.first == &x);
}
} // namespace p29_move_assignment_of_reference_member

// N4950 [pairs.spec]/1: operator== compares the members, and a member of
// reference type is compared by the value of the object it refers to.
namespace spec_p1_equality_of_reference_member {
void test() {
  int x = 4;
  int y = 4;
  std::pair<int &, int> to_x{x, 0};
  std::pair<int &, int> to_y{y, 0};
  assert(to_x == to_y);
  y = 5;
  assert(to_x != to_y);
}
} // namespace spec_p1_equality_of_reference_member

// N4950 [pair.astuple]/4: get<I>(p) returns a reference to the member, which
// for a member of reference type is a reference to the object it refers to.
namespace astuple_p4_get_of_reference_member {
void test() {
  int x = 1;
  std::pair<int &, int> to_x{x, 0};
  std::get<0>(to_x) = 7;
  assert(x == 7);
  std::get<1>(to_x) = 3;
  assert(to_x.second == 3);
}
} // namespace astuple_p4_get_of_reference_member

// N4950 [pairs.pair]/1, [dcl.ref]/1: a member of type reference to const
// refers to the object it was bound to and reads its current value.
namespace p1_reference_to_const_member {
void test() {
  int x = 1;
  std::pair<const int &, int> read_only{x, 0};
  x = 5;
  assert(read_only.first == 5);
  assert(&read_only.first == &x);
}
} // namespace p1_reference_to_const_member

// N4950 [pairs.pair]/29: the move assignment forwards p.first, which for a
// member of rvalue reference type is an rvalue, and assigns to the object the
// member refers to.
namespace p29_move_assignment_of_rvalue_reference_member {
void test() {
  int x = 2;
  std::pair<int &&, int> owned{std::move(x), 0};
  owned.first = 7;
  assert(x == 7);
  assert(&owned.first == &x);

  int a = 1;
  int b = 2;
  std::pair<int &&, int> to_a{std::move(a), 0};
  std::pair<int &&, int> to_b{std::move(b), 0};
  to_a = std::move(to_b);
  assert(a == 2);
  assert(&to_a.first == &a);
}
} // namespace p29_move_assignment_of_rvalue_reference_member

int main() {
  p2_move_constructor::test();
  p12_forwarding_constructor::test();
  p16_converting_move_constructor::test();
  p40_converting_move_assignment::test();
  over_match_oper_p3_4_rewritten_candidates::test();
  p22_copy_assignment_of_reference_member::test();
  p29_move_assignment_of_reference_member::test();
  spec_p1_equality_of_reference_member::test();
  astuple_p4_get_of_reference_member::test();
  p1_reference_to_const_member::test();
  p29_move_assignment_of_rvalue_reference_member::test();
  return 0;
}
