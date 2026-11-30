// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [class.base.init]/13.3: non-static data members are initialized in
// declaration order, so an initializer reads the members declared before it.
namespace p13_3_member_reads_earlier_member {
struct Pair {
  Pair(int first) : first(first), second(this->first + 1) {}
  int first;
  int second;
};

void test() {
  Pair pair(5);
  assert(pair.first == 5);
  assert(pair.second == 6);
}
} // namespace p13_3_member_reads_earlier_member

int main() {
  p13_3_member_reads_earlier_member::test();
  return 0;
}
