// no-compile: refcount
#include <assert.h>

typedef void V;

int main(void) {
  int a[4] = {0};
  void *p = &a[1], *q = &a[3];
  const V *r = q;
  assert(p - q == -8);
  assert(r - p == 8);
  assert(p - p == 0);
  return 0;
}
