#include <cassert>
#include <vector>

struct Foo {
  int v;
  int w = 7;
};

// N4950 [vector.cons]/4: vector(n) constructs n default-inserted elements, and
// a default-inserted element is value-initialized
// ([container.alloc.reqmts]/2.2).
namespace p4_value_initialized_elements {
void test() {
  std::vector<Foo> v(2);
  assert(v[0].v == 0 && v[0].w == 7);
  assert(v[1].v == 0 && v[1].w == 7);
}
} // namespace p4_value_initialized_elements

int main() {
  p4_value_initialized_elements::test();
  return 0;
}
