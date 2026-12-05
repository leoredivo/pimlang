// Input: AST from parser
// Output: C code in emulation setup format

// what we need to support pagerank:


// 1 parallel_for (v: graph.vertices) {
// 2 v.pagerank = 1.0 / graph.num_vertices;
// 3 v.next_pagerank = 0.15 / graph.num_vertices;
// 4 }
// 5 count = 0;
// 6 do {
// 7 parallel_for (v: graph.vertices) {
// 8 delta = 0.85 * v.pagerank / v.out_degree;
// 9 for (w: v.successors) {
// 10 atomic w.next_pagerank += delta;
// 11 }
// 12 }
// 13 diff = 0.0;
// 14 parallel_for (v: graph.vertices) {
// 15 atomic diff += abs(v.next_pagerank - v.pagerank);
// 16 v.pagerank = v.next_pagerank;
// 17 v.next_pagerank = 0.15 / graph.num_vertices;
// 18 }
// 19 } while (++count < max_iteration && diff > e);

// for loops
// setting variables
// storing values in arrays
// accessing values in arrays
// add, sub, mul, div, abs
// while loops
// near add on element of array


