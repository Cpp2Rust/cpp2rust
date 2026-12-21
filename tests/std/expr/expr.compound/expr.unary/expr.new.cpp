// ADDITIONAL_COMPILE_FLAGS: -std=c++23
#include <cassert>
#include <new>

int constructed = 0;
int destroyed = 0;

struct Counted {
  int v;
  int w = 7;
  Counted() : v(1) { ++constructed; }
  explicit Counted(int v) : v(v) { ++constructed; }
  ~Counted() { ++destroyed; }
};

struct Pod {
  int a;
  int b;
};

// N4950 [new.delete.placement]/2: operator new(size, ptr) returns ptr, and so
// the object is constructed in the storage that ptr points to.
namespace p2_constructs_in_allocated_storage {
void test() {
  constructed = destroyed = 0;
  void *storage = ::operator new(sizeof(Counted));
  Counted *p = new (storage) Counted(5);
  assert(p == storage);
  assert(constructed == 1 && destroyed == 0);
  assert(p->v == 5 && p->w == 7);
  p->v = 6;
  assert(static_cast<Counted *>(storage)->v == 6);

  p->~Counted();
  assert(destroyed == 1);
  Counted *q = new (storage) Counted;
  assert(q == storage);
  assert(q->v == 1 && constructed == 2);
  q->~Counted();
  assert(destroyed == 2);
  ::operator delete(storage);
}
} // namespace p2_constructs_in_allocated_storage

namespace p2_constructs_in_storage_of_an_object {
void test() {
  constructed = destroyed = 0;
  {
    Counted object(3);
    object.~Counted();
    new (&object) Counted(4);
    assert(object.v == 4);
    assert(constructed == 2 && destroyed == 1);
  }
  assert(destroyed == 2);

  int x = 1;
  int y = x;
  new (&x) int(2);
  assert(y == 1 && x == 2);
}
} // namespace p2_constructs_in_storage_of_an_object

namespace p2_initializer_reads_the_old_object {
void test() {
  Counted object(3);
  Counted *p = new (&object) Counted(object.v + object.w);
  assert(p->v == 10 && p->w == 7);
}
} // namespace p2_initializer_reads_the_old_object

// N4950 [expr.new]/24: without an initializer, the object is
// default-initialized; otherwise it is direct-initialized.
namespace p24_initialization {
void test() {
  void *storage = ::operator new(sizeof(Pod));
  int *i = new (storage) int;
  *i = 8;
  assert(*i == 8);
  i = new (storage) int();
  assert(*i == 0);
  Pod *pod = new (storage) Pod{1, 2};
  assert(pod->a == 1 && pod->b == 2);
  pod = new (storage) Pod();
  assert(pod->a == 0 && pod->b == 0);
  ::operator delete(storage);
}
} // namespace p24_initialization

int main() {
  p2_constructs_in_allocated_storage::test();
  p2_constructs_in_storage_of_an_object::test();
  p2_initializer_reads_the_old_object::test();
  p24_initialization::test();
  return 0;
}
