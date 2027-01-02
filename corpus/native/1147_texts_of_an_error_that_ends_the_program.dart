class Failure {
  @override
  String toString() {
    print('text');
    return 'the text';
  }
}

// An error that ends the program is described twice: for who listens, and to be written.
void main() {
  print('start');
  try {
    throw Failure();
  } finally {
    print('end');
  }
}
