// XFAIL: unsafe
// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [dcl.init.general]/6.2: the padding bits of a zero-initialized class
// are zero bits.
namespace p6_2_zero_initialized_padding {
struct Padded {
  char letter;
  int number;
};

struct TailPadded {
  int number;
  char letter;
};

struct HoldsPadded {
  char letter;
  Padded inner;
  short small;
};

static Padded static_padded;
static TailPadded static_tail_padded;
static HoldsPadded static_holds_padded;
static Padded static_padded_array[2];

void check_zero_bytes(const unsigned char *bytes, unsigned long size) {
  for (unsigned long i = 0; i < size; ++i) {
    assert(bytes[i] == 0);
  }
}

void test() {
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&static_padded),
                   sizeof(Padded));
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&static_tail_padded),
                   sizeof(TailPadded));
  check_zero_bytes(
      reinterpret_cast<const unsigned char *>(&static_holds_padded),
      sizeof(HoldsPadded));
  check_zero_bytes(
      reinterpret_cast<const unsigned char *>(&static_padded_array),
      sizeof(static_padded_array));

  Padded value_padded = Padded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&value_padded),
                   sizeof(Padded));
  HoldsPadded value_holds_padded = HoldsPadded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(&value_holds_padded),
                   sizeof(HoldsPadded));

  Padded *heap_padded = new Padded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(heap_padded),
                   sizeof(Padded));
  delete heap_padded;
  TailPadded *heap_tail_padded = new TailPadded();
  check_zero_bytes(reinterpret_cast<const unsigned char *>(heap_tail_padded),
                   sizeof(TailPadded));
  delete heap_tail_padded;
}
} // namespace p6_2_zero_initialized_padding

int main() {
  p6_2_zero_initialized_padding::test();
  return 0;
}
