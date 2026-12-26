#include <assert.h>
#include <stdlib.h>
#include <string.h>

struct S {
  int before;
  unsigned char mask[4];
  int after;
};

struct Inner {
  int a[2];
  int b;
};

struct Outer {
  struct Inner inner;
};

int main(void) {
  struct Outer o = {0};
  struct Inner *p = &o.inner;
  assert((p->a + 2 == &p->b) == ((p->a + 2 <= &p->b) && (p->a + 2 >= &p->b)));

  struct S *s = malloc(sizeof(struct S));
  assert(s != NULL);
  s->before = 1;
  memset(s->mask, 5, sizeof(s->mask));
  s->after = 2;
  *(unsigned char *)&s->mask = 7;
  unsigned char out[4];
  memcpy(out, &s->mask, sizeof(s->mask));
  assert(out[0] == 7 && out[3] == 5);
  assert(s->before == 1 && s->after == 2);
  free(s);
  return 0;
}
