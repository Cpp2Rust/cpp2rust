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

int main() {
  p15_value_initialized_elements::test();
  return 0;
}
