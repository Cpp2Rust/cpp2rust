// XFAIL: refcount, unsafe
// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <string>

// N4950 [class.temporary]/4: a temporary object is destroyed as the last step
// in evaluating the full-expression that contains the point where it was
// created, so a pointer into it stays valid until then.
namespace p4_pointer_into_argument_temporary {
struct Text {
  std::string chars;
  Text(const char *chars) : chars(chars) {}
  const char *data() const { return chars.c_str(); }
};

const char *data_of(const Text &text) { return text.data(); }

Text make() { return Text("hello"); }

void test() {
  char first = *data_of(make());
  assert(first == 'h');
}
} // namespace p4_pointer_into_argument_temporary

int main() {
  p4_pointer_into_argument_temporary::test();
  return 0;
}
