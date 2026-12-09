#include <stdio.h>
#include <stdlib.h>
#include <math.h>

// CSR format example:
// graph: (0, 1), (0, 2), (1, 2), (2, 0)
// offsets = [0, 2, 3, 4]
// edges = [1, 2, 2, 0]
// to get edges of vertex 1:
// offsets[1] = 2, offsets[2] = 3 -> edges are edges[2] = 2; (1, 2)
// to get edges of vertex 0:
// offsets[0] = 0, offsets[1] = 2 -> edges are edges[0] = 1, edges[1] = 2; (0, 1), (0, 2)
void push(int **arr, int val, int *len, int *cap) {
    if (*len >= *cap) {
        *cap *= 2;
        *arr = realloc(*arr, *cap * sizeof(int));
    }
    (*arr)[(*len)++] = val;
}

// Merges the two sorted halves [lo, mid) and [mid, hi) into one sorted run.
// dst_verts is moved exactly the same way as src_verts, so each edge's
// source and destination stay at the same index.
void merge(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
           int lo, int mid, int hi) {
    int i = lo;  // next edge in the left half
    int j = mid; // next edge in the right half
    int k = lo;  // next free slot in tmp

    // take the smaller source from the front of either half
    while (i < mid && j < hi) {
        // <= (not <) keeps edges with the same source in their original order
        if (src_verts[i] <= src_verts[j]) {
            tmp_src[k] = src_verts[i];
            tmp_dst[k] = dst_verts[i];
            i++;
        } else {
            tmp_src[k] = src_verts[j];
            tmp_dst[k] = dst_verts[j];
            j++;
        }
        k++;
    }

    // one half ran out; copy what's left of the other
    while (i < mid) {
        tmp_src[k] = src_verts[i];
        tmp_dst[k] = dst_verts[i];
        i++;
        k++;
    }
    while (j < hi) {
        tmp_src[k] = src_verts[j];
        tmp_dst[k] = dst_verts[j];
        j++;
        k++;
    }

    // copy the merged run back into the real arrays
    for (k = lo; k < hi; k++) {
        src_verts[k] = tmp_src[k];
        dst_verts[k] = tmp_dst[k];
    }
}

// Sorts the edges in [lo, hi) by source vertex.
void merge_sort(int *src_verts, int *dst_verts, int *tmp_src, int *tmp_dst,
                int lo, int hi) {
    if (hi - lo < 2) {
        return; // 0 or 1 edges are already sorted
    }
    int mid = lo + (hi - lo) / 2;
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid);
    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, mid, hi);
    merge(src_verts, dst_verts, tmp_src, tmp_dst, lo, mid, hi);
}

// Sorts edges by source vertex in increasing order, keeping each
// dst_verts[i] paired with its src_verts[i].
void sort(int *src_verts, int *dst_verts, int len) {
    if (len < 2) {
        return;
    }
    // scratch space for merging, allocated once for the whole sort
    int *tmp_src = (int *)malloc(len * sizeof(int));
    int *tmp_dst = (int *)malloc(len * sizeof(int));
    if (tmp_src == NULL || tmp_dst == NULL) {
        printf("Error allocating memory for sort\n");
        exit(1);
    }

    merge_sort(src_verts, dst_verts, tmp_src, tmp_dst, 0, len);

    free(tmp_src);
    free(tmp_dst);
}

void read_graph(char *path, int **offsets, int **edges, int *num_verts, int *num_edges) {
    FILE* file = fopen(path, "r");
    if (file == NULL) { printf("Error reading file\n"); exit(1); }

    int *src_verts = (int *)malloc(4096 * sizeof(int));
    int *dst_verts = (int *)malloc(4096 * sizeof(int));
    int src_len = 0;
    int src_cap = 4096;
    int dst_len = 0;
    int dst_cap = 4096;

    int v1;
    int v2;

    while (fscanf(file, "%d %d", &v1, &v2) == 2) {
        push(&src_verts, v1, &src_len, &src_cap);
        push(&dst_verts, v2, &dst_len, &dst_cap);
        // printf("vert len: %d\n", vert_len);
    }
    fclose(file);
    sort(src_verts, dst_verts, src_len);

    int max_vert = 0;
    for (int i = 0; i < src_len; i++) {
        if (src_verts[i] > max_vert) {
            max_vert = src_verts[i];
        }
        if (dst_verts[i] > max_vert) {
            max_vert = dst_verts[i];
        }
    }
    // for (int i = 0; i < src_len; i++) {
    //     printf("%d %d\n", src_verts[i], dst_verts[i]);
    // }
    // fill in offsets and edges
    *edges = dst_verts;
    *offsets = (int *)malloc((max_vert + 2) * sizeof(int));
    int i = 0;

    for (int v = 0; v <= max_vert + 1; v++) {
        while (i < src_len && src_verts[i] < v) {
            i++;
        }
        (*offsets)[v] = i;
    }
    *num_verts = max_vert + 1;
    *num_edges = src_len;
    free(src_verts);
    
}

// Writes the CSR graph as whitespace-separated ints so pagerank.pim can read
// it with input():
//   num_verts num_edges
//   offsets[0] ... offsets[num_verts]   (num_verts + 1 ints)
//   edges[0]   ... edges[num_edges - 1] (num_edges ints)
void write_csr(char *path, int *offsets, int *edges, int num_verts, int num_edges) {
    FILE *file = fopen(path, "w");
    if (file == NULL) { printf("Error opening %s for writing\n", path); exit(1); }

    fprintf(file, "%d %d\n", num_verts, num_edges);
    for (int v = 0; v <= num_verts; v++) {
        fprintf(file, "%d\n", offsets[v]);
    }
    for (int e = 0; e < num_edges; e++) {
        fprintf(file, "%d\n", edges[e]);
    }
    fclose(file);
}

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
float* pagerank(int *offsets, int *edges, int num_verts) {
    float *pageranks = (float *)malloc(num_verts * sizeof(float));
    float *next_pageranks = (float *)malloc(num_verts * sizeof(float));
    float diff = 0.0;
    float e = 0.0001;
    int max_iteration = 100;

    for (int v = 0; v < num_verts; v++) {
        pageranks[v] = 1.0 / num_verts;
        next_pageranks[v] = 0.15 / num_verts;
    }
    int count = 0;
    do {
        for (int v = 0; v < num_verts; v++) {
            int out_degree = offsets[v + 1] - offsets[v];
            float delta = 0.85 * pageranks[v] / out_degree;
            for (int w = 0; w < out_degree; w++) {
                int neighbor = edges[offsets[v] + w];
                next_pageranks[neighbor] += delta;
            }
        }
        diff = 0.0;
        for (int v = 0; v < num_verts; v++) {
            diff += fabs(next_pageranks[v] - pageranks[v]);
            pageranks[v] = next_pageranks[v];
            next_pageranks[v] = 0.15 / num_verts;
        }
    } while (++count < max_iteration && diff > e);
    free(next_pageranks);
    return pageranks;
}

int main() {
    int *offsets;
    int *edges;
    int num_edges;
    int num_verts;

    read_graph("email-Eu-core.txt", &offsets, &edges, &num_verts, &num_edges);
    // write_csr("email-Eu-core.csr", offsets, edges, num_verts, num_edges);

    float *page_weights = pagerank(offsets, edges, num_verts);

    for (int i = 0; i < num_verts; i++) {
        printf("%d: %f\n", i, page_weights[i]);
    }

    free(page_weights);
    free(offsets);
    free(edges);

    // for (int i = 0; i < )
}