#include <assert.h>
#include <stddef.h>
#include <stdlib.h>

unsigned long call_with_ulong(unsigned long (*g)(unsigned long)) {
  return g(3) + 1;
}

unsigned long same_type(unsigned long a) { return a; }
unsigned long via_size_t_param(size_t b) { return b; }
size_t via_size_t_return(unsigned long b) { return b; }

struct pair {
  int a;
  int b;
};

unsigned long pair_scaled(struct pair p, size_t n) { return p.a * n + p.b; }
struct pair make_pair(size_t n) {
  struct pair p = {(int)n, (int)n * 2};
  return p;
}

typedef void (*handler)(int);

static int handled = 0;

_Noreturn static void die(int code) { exit(code - code); }

// It ends with a call to another noreturn function.
__attribute__((noreturn)) static void die_twice(int code) { die(code); }

// It ends with a statement that doesn't return, but isn't a call.
_Noreturn static void die_in_loop(int code) {
  while (1) {
    if (code > 0) {
      die(code);
    }
    code++;
  }
}

// It returns the result of a call, which doesn't return.
_Noreturn static void die_in_return(int code) {
  if (code > 0) {
    return die(code);
  }
  abort();
}

static void handle(int code) { handled += code; }

// The functions below don't return a value on all paths, but don't return
// either on those on which they don't.
static int user_function(int x) {
  if (x > 0) {
    return x;
  }
  die_twice(x);
}

static int library_function(int x) {
  if (x > 0) {
    return x;
  }
  exit(1);
}

static int not_last(int x) {
  if (x > 0) {
    return x;
  } else {
    die_in_loop(x);
  }
}

static int in_expression(int x) { return x > 0 ? x : (die_in_return(x), 0); }

static handler global_handler = die;

static void call(handler h, int code) { h(code); }

int main() {
  assert(call_with_ulong(same_type) == 4);
  assert(call_with_ulong(via_size_t_param) == 4);
  assert(call_with_ulong((unsigned long (*)(unsigned long))via_size_t_return) ==
         4);

  typedef unsigned long (*ulong_fn)(unsigned long);
  typedef unsigned long (*size_t_fn)(size_t);
  size_t_fn original = via_size_t_param;
  ulong_fn adapted = (ulong_fn)original;
  size_t_fn back = (size_t_fn)adapted;
  assert(back == original);
  assert(back(5) == 5);

  typedef unsigned long (*pair_ulong_fn)(struct pair, unsigned long);
  pair_ulong_fn scaled = (pair_ulong_fn)pair_scaled;
  struct pair p = {3, 4};
  assert(scaled(p, 10) == 34);

  typedef struct pair (*make_ulong_fn)(unsigned long);
  make_ulong_fn make = (make_ulong_fn)make_pair;
  struct pair q = make(5);
  assert(q.a == 5);
  assert(q.b == 10);

  assert(user_function(1) == 1);
  assert(library_function(2) == 2);
  assert(not_last(3) == 3);
  assert(in_expression(4) == 4);

  // noreturn is not part of the type of the function.
  handler h = handle;
  h(5);
  assert(handled == 5);
  assert(h != die);
  h = die;
  assert(h == die);
  assert(h == global_handler);
  assert(h != die_twice);

  // This exits with 0.
  call(h, 6);
  return 1;
}
