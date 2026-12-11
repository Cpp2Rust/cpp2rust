// ADDITIONAL_COMPILE_FLAGS: -std=c++20
#include <cassert>
#include <vector>

// N4950 [vector.erasure]/1: erase(c, value) removes the elements equal to value
// and returns how many it removed.
namespace p1_erase_ints {
void test() {
  std::vector<int> v = {1, 2, 1, 3, 1};
  assert(std::erase(v, 1) == 3);
  assert(v.size() == 2 && v[0] == 2 && v[1] == 3);
  assert(std::erase(v, 4) == 0);
  assert(v.size() == 2);
}
} // namespace p1_erase_ints

// N4950 [vector.erasure]/1: erase(c, value) compares with the operator== of
// the element type and keeps the order of the remaining elements.
namespace p1_erase_records {
struct Item {
  int key;
  int payload;
  bool operator==(const Item &other) const { return key == other.key; }
};

void test() {
  std::vector<Item> v = {{1, 10}, {2, 20}, {1, 30}, {3, 40}};
  assert(std::erase(v, Item{1, 0}) == 2);
  assert(v.size() == 2);
  assert(v[0].key == 2 && v[0].payload == 20);
  assert(v[1].key == 3 && v[1].payload == 40);
}
} // namespace p1_erase_records

int main() {
  p1_erase_ints::test();
  p1_erase_records::test();
  return 0;
}
