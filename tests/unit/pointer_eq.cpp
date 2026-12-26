#include <cassert>
#include <cstdint>

struct Rows {
  int m[4][2];
  int a[2][2];
};

struct Outer {
  Rows rows;
};

struct Empty {};

struct EmptyWithCtor {
  EmptyWithCtor() {}
};

struct EmptyMember {
  Empty e;
  int x;
};

int main() {
  // Same variable, same pointer.
  int x = 5;
  const int *p1 = &x;
  const int *p2 = &x;
  assert(p1 == p2);

  // Different variables, different pointers.
  int y = 5;
  const int *p3 = &y;
  assert(p1 != p3);

  // Array pointer equals pointer to first element.
  int arr[] = {1, 2, 3};
  int *p = arr;
  assert(p == arr);
  assert(p + 1 == &arr[1]);
  assert(p + 2 == &arr[2]);

  // reinterpret_cast roundtrip preserves equality.
  int val = 42;
  int *orig = &val;
  unsigned char *as_bytes = reinterpret_cast<unsigned char *>(orig);
  int *back = reinterpret_cast<int *>(as_bytes);
  assert(orig == back);

  // reinterpret_cast roundtrip on array.
  unsigned char *arr_bytes = reinterpret_cast<unsigned char *>(arr);
  int *arr_back = reinterpret_cast<int *>(arr_bytes);
  assert(arr_back == arr);
  assert(arr_back + 1 == &arr[1]);

  // Rows of different arrays of a struct.
  Outer o = {};
  Rows *r = &o.rows;
  int *m2 = r->m[2];
  int *a0 = r->a[0];
  assert(m2 != a0);
  assert(m2 < a0);
  void *vm2 = m2;
  void *va0 = a0;
  assert(vm2 != va0);
  assert(m2 == &r->m[2][0]);
  assert(m2 + 1 == &r->m[2][1]);
  assert(r->m[3] + 2 == a0);

  // Objects of empty structs have different addresses.
  Empty empties[3];
  int count = 0;
  for (Empty *e = empties; e < empties + 3; ++e) {
    ++count;
  }
  assert(count == 3);
  assert(empties + 1 != empties);
  assert(&empties[2] - empties == 2);
  EmptyWithCtor with_ctor[2];
  assert(&with_ctor[0] != &with_ctor[1]);
  Empty *allocated = new Empty[2]{};
  assert(allocated + 1 > allocated);
  delete[] allocated;
  assert(sizeof(Empty) == 1 && sizeof(EmptyMember) == 8);
  EmptyMember member = {{}, 5};
  EmptyMember copy = member;
  assert(copy.x == 5);

  return 0;
}
