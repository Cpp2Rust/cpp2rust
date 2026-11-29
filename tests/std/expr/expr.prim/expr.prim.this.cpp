// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>

// N4950 [expr.prim.this]/1: in a default member initializer, this names the
// object whose member is initialized.
namespace p1_default_member_initializer_names_object {
struct Holder {
  Holder(int value) : value(value) {
    assert(self == this);
    assert(self->value == value);
  }
  Holder *self = this;
  int value;
};

void test() {
  Holder holder(4);
  assert(holder.value == 4);
}
} // namespace p1_default_member_initializer_names_object

// N4950 [expr.prim.this]/1: in a mem-initializer, this names the object being
// constructed.
namespace p1_mem_initializer_names_object {
struct Holder {
  Holder(int value) : self(this), value(value) {
    assert(self == this);
    self->value += 1;
    assert(this->value == value + 1);
  }
  Holder *self;
  int value;
};

void test() {
  Holder holder(4);
  assert(holder.value == 5);
}
} // namespace p1_mem_initializer_names_object

int main() {
  p1_default_member_initializer_names_object::test();
  p1_mem_initializer_names_object::test();
  return 0;
}
