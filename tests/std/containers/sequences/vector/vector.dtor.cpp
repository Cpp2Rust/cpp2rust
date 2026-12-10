#include <cassert>
#include <new>
#include <vector>

int destroyed = 0;

struct Counted {
  int v;
  ~Counted() { destroyed++; }
};

struct Holder {
  std::vector<Counted> items;
};

// N4950 [container.reqmts]/25: a.~X() destroys every element of a.
namespace p25_scope_exit_destroys_elements {
void test() {
  destroyed = 0;
  {
    std::vector<Counted> v(3);
    assert(destroyed == 0);
  }
  assert(destroyed == 3);
}
} // namespace p25_scope_exit_destroys_elements

namespace p25_member_destroys_elements {
void test() {
  {
    Holder h{std::vector<Counted>(2)};
    destroyed = 0;
  }
  assert(destroyed == 2);
}
} // namespace p25_member_destroys_elements

namespace p25_explicit_destructor_destroys_elements {
void test() {
  destroyed = 0;
  std::vector<Counted> *p = new std::vector<Counted>(4);
  assert(destroyed == 0);
  p->~vector();
  assert(destroyed == 4);
  ::operator delete(p);
}
} // namespace p25_explicit_destructor_destroys_elements

int main() {
  p25_scope_exit_destroys_elements::test();
  p25_member_destroys_elements::test();
  p25_explicit_destructor_destroys_elements::test();
  return 0;
}
