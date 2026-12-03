#include <cassert>
#include <vector>

struct Ratio {
  int num;
  operator int() const { return num; }
};

struct Level {
  int raw;
  operator short() const { return static_cast<short>(raw); }
  operator long() const { return raw * 100L; }
};

int main() {
  Ratio ratios[] = {{1}, {2}};
  std::vector<long> longs;
  longs.insert(longs.end(), ratios, ratios + 2);
  assert(longs[0] == 1 && longs[1] == 2);

  Level levels[] = {{3}, {4}};
  std::vector<int> ints;
  ints.insert(ints.end(), levels, levels + 2);
  assert(ints[0] == 3 && ints[1] == 4);
  return 0;
}
