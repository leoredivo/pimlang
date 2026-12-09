#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include "pim_ops.h"

int main(void) {
    pim_init();

    int n_nodes = 0;
    if (scanf("%d", &n_nodes) != 1) exit(1);
    int n_floats = 0;
    if (scanf("%d", &n_floats) != 1) exit(1);
    int head_idx = 0;
    if (scanf("%d", &head_idx) != 1) exit(1);
    int zero = 0;
    float nf = n_floats;
    int ints_per_ptr = 2;
    int* next = (pim_alloc((n_nodes) * sizeof(int)));
    int i = 0;
    while ((i < n_nodes)) {
        if (scanf("%d", &(next[i])) != 1) exit(1);
        i = (i + 1);
    }
    float*** nodes = (pim_alloc(((n_nodes * ints_per_ptr)) * sizeof(int)));
    i = 0;
    while ((i < n_nodes)) {
        float** node = (pim_alloc(((2 * ints_per_ptr)) * sizeof(int)));
        float* vals = (pim_alloc((nf) * sizeof(float)));
        int j = 0;
        while ((j < n_floats)) {
            if (scanf("%f", &(vals[j])) != 1) exit(1);
            j = (j + 1);
        }
        (node[1]) = vals;
        (nodes[i]) = node;
        i = (i + 1);
    }
    int tail_idx = 0;
    i = 0;
    while ((i < n_nodes)) {
        if (((next[i]) == (-1))) {
            ((nodes[i])[0]) = 0;
            tail_idx = i;
        } else {
            ((nodes[i])[0]) = (float*)near_chase((void*)(nodes[(next[i])]), zero, 0);
        }
        i = (i + 1);
    }
    float** head = (nodes[head_idx]);
    float** tail = 0;
    tail = (float**)near_chase((void*)head, (n_nodes - 1), 0);
    printf("%d\n", (tail == (nodes[tail_idx])));

    return 0;
}
