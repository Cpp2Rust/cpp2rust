#include <assert.h>

int main(void) {
  char buf[2];
  char *p = buf, *q;
  q = p += 1;
  assert(q == buf + 1);
  q = p -= 1;
  assert(p == buf);
  assert(q == buf);
  p += 1;
  int i = 0;
  q = *(&p + i++) -= 1;
  assert(i == 1);
  assert(p == buf);
  assert(q == buf);

  char out;
  switch (out = 'x') {
  case 'x':
    assert(1);
    break;
  default:
    assert(0);
    break;
  }
  assert(out == 'x');
  return 0;
}
