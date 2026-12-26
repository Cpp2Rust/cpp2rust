#include <assert.h>
#include <stdint.h>

#define UNCONST(p) ((void *)(uintptr_t)(const void *)(p))

void set(int &r) { r = 7; }

template <typename T> void set_through(const T &v) { set(const_cast<T &>(v)); }

struct Object {
  int f;
  int a[2];
};
void set_eleven(const int &r) { const_cast<int &>(r) = 11; }

static void test_writes_through_const() {
  int x = 1;
  const int &c = x;
  int &m = const_cast<int &>(c);
  m = 2;
  assert(c == 2 && x == 2);
  unsigned &u = (unsigned &)c;
  u = 3;
  assert(x == 3);
  set_eleven(x);
  assert(x == 11);
  Object s = {1, {2, 3}};
  const Object &cs = s;
  Object &ms = const_cast<Object &>(cs);
  ms.f = 4;
  const_cast<int &>(cs.a[1]) = 5;
  assert(s.f == 4 && s.a[1] == 5);
  const int (&ca)[2] = s.a;
  int (&ma)[2] = const_cast<int (&)[2]>(ca);
  ma[0] = 6;
  assert(s.a[0] == 6);
  int *p = &x;
  const int &d = *p;
  const_cast<int &>(d) = 12;
  const int *q = &c;
  *const_cast<int *>(q) = 13;
  int *w = const_cast<int *>(q);
  *w += 1;
  const_cast<int *>(q)[0] += 1;
  assert(x == 15);
}

int main() {
  const int a = 1;
  const int *p = &a;
  auto q = static_cast<int *>(UNCONST(p));
  assert(p == q);

  int v = 1;
  const int &cr = v;
  set(const_cast<int &>(cr));
  assert(v == 7);
  v = 0;
  set_through(v);
  assert(v == 7);
  test_writes_through_const();
  return 0;
}
