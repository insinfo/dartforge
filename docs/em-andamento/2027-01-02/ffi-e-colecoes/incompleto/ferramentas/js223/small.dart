void main() { try { print(int.parse('x')); } catch (e) { print(e); } print([1, 2].map((x) => x + 1).join(',')); }
