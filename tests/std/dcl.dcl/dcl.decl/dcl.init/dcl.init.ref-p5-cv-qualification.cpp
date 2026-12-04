// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [dcl.init.ref]/5.1: a reference binds to an object that is less
// cv-qualified than the type it refers to, for const, volatile and both.
namespace p5_1_more_cv_qualified_reference {
void test() {
  int x = 1;
  const int &read_only = x;
  volatile int &unstable = x;
  const volatile int &read_only_unstable = x;
  unstable = 2;
  assert(read_only == 2);
  assert(read_only_unstable == 2);
  assert(&read_only == &x);
  assert(&unstable == &x);
  assert(&read_only_unstable == &x);
}
} // namespace p5_1_more_cv_qualified_reference

// N4950 [dcl.init.ref]/5.1, [over.ics.rank]/3.2.6: of two references that
// bind, the one to the less cv-qualified type is chosen.
namespace p5_1_overloads_by_cv_qualification {
int which(int &) { return 1; }
int which(const int &) { return 2; }
int which(volatile int &) { return 3; }
int which(const volatile int &) { return 4; }

void test() {
  int plain = 0;
  const int read_only = 0;
  volatile int unstable = 0;
  const volatile int read_only_unstable = 0;
  assert(which(plain) == 1);
  assert(which(read_only) == 2);
  assert(which(unstable) == 3);
  assert(which(read_only_unstable) == 4);
}
} // namespace p5_1_overloads_by_cv_qualification

int main() {
  p5_1_more_cv_qualified_reference::test();
  p5_1_overloads_by_cv_qualification::test();
  return 0;
}
