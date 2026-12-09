#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <string.h>
#include <math.h>
#include "pim_ops.h"

int main(void) {
    pim_init();

    int num_verts = 0;
    if (scanf("%d", &num_verts) != 1) exit(1);
    int num_edges = 0;
    if (scanf("%d", &num_edges) != 1) exit(1);
    float nv = num_verts;
    int* offsets = (pim_alloc(((num_verts + 1)) * sizeof(int)));
    int* edges = (pim_alloc((num_edges) * sizeof(int)));
    float* pageranks = (pim_alloc((nv) * sizeof(float)));
    float* next_pageranks = (pim_alloc((nv) * sizeof(float)));
    float* delta_buf = (pim_alloc((1.0f) * sizeof(float)));
    int i = 0;
    while ((i <= num_verts)) {
        if (scanf("%d", &(offsets[i])) != 1) exit(1);
        i = (i + 1);
    }
    i = 0;
    while ((i < num_edges)) {
        if (scanf("%d", &(edges[i])) != 1) exit(1);
        i = (i + 1);
    }
    float e = 0.0001f;
    int max_iteration = 100;
    float base_rank = (0.15f / nv);
    int v = 0;
    while ((v < num_verts)) {
        (pageranks[v]) = (1.0f / nv);
        (next_pageranks[v]) = base_rank;
        v = (v + 1);
    }
    int count = 0;
    float diff = 0.0f;
    bool again = true;
    while (again) {
        v = 0;
        while ((v < num_verts)) {
            int start = (offsets[v]);
            int out_degree = ((offsets[(v + 1)]) - start);
            if ((out_degree > 0)) {
                (delta_buf[0]) = ((0.85f * (pageranks[v])) / out_degree);
                int w = 0;
                while ((w < out_degree)) {
                    int neighbor = (edges[(start + w)]);
                    float* dst = (next_pageranks + neighbor);
                    near_add_f(dst, dst, delta_buf, 1);
                    w = (w + 1);
                }
            }
            v = (v + 1);
        }
        diff = 0.0f;
        v = 0;
        while ((v < num_verts)) {
            diff = (diff + fabsf(((next_pageranks[v]) - (pageranks[v]))));
            (pageranks[v]) = (next_pageranks[v]);
            (next_pageranks[v]) = base_rank;
            v = (v + 1);
        }
        count = (count + 1);
        again = ((count < max_iteration) && (diff > e));
    }
    v = 0;
    while ((v < num_verts)) {
        printf("%f\n", (pageranks[v]));
        v = (v + 1);
    }

    return 0;
}
