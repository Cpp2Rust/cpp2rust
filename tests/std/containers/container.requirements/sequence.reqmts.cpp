#include <cassert>
#include <vector>

// N4950 [sequence.reqmts]/37-38: a.insert(p, i, j) requires T to be
// Cpp17EmplaceConstructible into X from *i, and inserts copies of the elements
// in [i, j) before p.
namespace p38_insert_range_by_conversion_function {
struct Ratio {
  int num;
  operator int() const { return num; }
};

void test() {
  Ratio ratios[] = {{1}, {2}};
  std::vector<long> longs;
  longs.insert(longs.end(), ratios, ratios + 2);
  assert(longs[0] == 1 && longs[1] == 2);
}
} // namespace p38_insert_range_by_conversion_function

namespace p38_insert_range_best_conversion_function {
struct Level {
  int raw;
  operator short() const { return static_cast<short>(raw); }
  operator long() const { return raw * 100L; }
};

void test() {
  Level levels[] = {{3}, {4}};
  std::vector<int> ints;
  ints.insert(ints.end(), levels, levels + 2);
  assert(ints[0] == 3 && ints[1] == 4);
}
} // namespace p38_insert_range_best_conversion_function

int main() {
  p38_insert_range_by_conversion_function::test();
  p38_insert_range_best_conversion_function::test();
  return 0;
}
