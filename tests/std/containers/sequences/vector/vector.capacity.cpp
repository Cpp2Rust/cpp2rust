#include <cassert>
#include <vector>

struct Foo {
  int v;
  int w = 7;
};

// N4950 [vector.capacity]/15: resize(sz) appends sz - size() default-inserted
// elements, and a default-inserted element is value-initialized
// ([container.alloc.reqmts]/2.2), even in storage that held an erased element.
namespace p15_value_initialized_elements {
void test() {
  std::vector<Foo> v(1);
  v[0].v = 5;
  v[0].w = 9;
  v.resize(0);
  v.resize(2);
  assert(v[0].v == 0 && v[0].w == 7);
  assert(v[1].v == 0 && v[1].w == 7);
}
} // namespace p15_value_initialized_elements

// N4950 [vector.capacity]/17-18: resize(sz, c) requires only that T is
// Cpp17CopyInsertable, and appends sz - size() copies of c.
namespace p18_copy_insertable_only {
struct Fixed {
  const int v;
  // Not Cpp17CopyAssignable, as it returns void. It is declared because older
  // versions of libstdc++ instantiate the assignment, but never execute it.
  void operator=(const Fixed &) { assert(false); }
};

void test() {
  std::vector<Fixed> v{{1}};
  v.resize(4, v[0]);
  assert(v.size() == 4);
  for (const Fixed &f : v) {
    assert(f.v == 1);
  }
  v.resize(2, Fixed{9});
  assert(v.size() == 2 && v[1].v == 1);
}
} // namespace p18_copy_insertable_only

int main() {
  p15_value_initialized_elements::test();
  p18_copy_insertable_only::test();
  return 0;
}
