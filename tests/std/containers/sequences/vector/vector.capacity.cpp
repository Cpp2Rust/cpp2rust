#include <cassert>
#include <vector>

// N4950 [vector.capacity]/17-18: resize(sz, c) requires only that T is
// Cpp17CopyInsertable, and appends sz - size() copies of c.
namespace p18_copy_insertable_only {
struct Fixed {
  const int v;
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
  p18_copy_insertable_only::test();
  return 0;
}
