// panic-ub
// ADDITIONAL_COMPILE_FLAGS: -fsanitize=unreachable -fsanitize-trap=unreachable

static void other(int *x) { ++*x; }

[[noreturn]] static void returns(int *x) {
  if (*x > 0) {
    return;
  }
  return other(x);
}

[[noreturn]] static void falls_off(int *x) { ++*x; }

int main() {
  int x = 0;
  returns(&x);
  // Not reached, as the call above panics.
  falls_off(&x);
}
