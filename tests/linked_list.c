#include <stdio.h>
#include <stdlib.h>

// Linked list with no structs, so it maps directly onto pimlang.
// Each node is a 2-slot block of pointers:
//   node[0] = next node (NULL at the tail), at offset 0 so near_chase(p, n) works
//   node[1] = float array of n_floats_per_node values
// The nodes are linked in a shuffled order, so following next jumps around
// memory instead of walking forward through consecutive allocations.

// Writes the list to path so a pimlang program can rebuild it with Input()
// instead of generating it. Pointers can't be saved, so nodes are numbered in
// allocation order (0 .. n_nodes-1) and links are stored as those numbers.
// Whitespace-separated:
//   n_nodes n_floats_per_node head
//   next[0] ... next[n_nodes-1]        (number of node i's next node, -1 at the tail)
//   vals of node 0, node 1, ...        (n_nodes * n_floats_per_node floats)
// To rebuild: allocate nodes 0 .. n_nodes-1 in order, fill their vals, then set
// node i's next pointer to node next[i]. Allocating in order keeps the same
// fragmentation, since the links still jump around the allocation order.
void write_list(char *path, void ***nodes, int *next, int head,
                int n_nodes, int n_floats_per_node) {
    FILE *file = fopen(path, "w");
    if (file == NULL) { printf("Error opening %s for writing\n", path); exit(1); }

    fprintf(file, "%d %d %d\n", n_nodes, n_floats_per_node, head);
    for (int i = 0; i < n_nodes; i++) {
        fprintf(file, "%d\n", next[i]);
    }
    for (int i = 0; i < n_nodes; i++) {
        float *vals = (float *)nodes[i][1];
        for (int j = 0; j < n_floats_per_node; j++) {
            fprintf(file, "%f\n", vals[j]);
        }
    }
    fclose(file);
}

int main() {
    int n_nodes = 10000;
    int n_floats_per_node = 20;

    // allocate every node (and its values) up front, in allocation order
    void ***nodes = (void ***)malloc(n_nodes * sizeof(void **));
    int i = 0;
    while (i < n_nodes) {
        void **node = (void **)malloc(2 * sizeof(void *));
        float *vals = (float *)malloc(n_floats_per_node * sizeof(float));
        int j = 0;
        while (j < n_floats_per_node) {
            vals[j] = 1.0;
            j = j + 1;
        }
        node[0] = NULL;
        node[1] = vals;
        nodes[i] = node;
        i = i + 1;
    }

    // order[k] = number of the k-th node in the list. Start in allocation order,
    // then Fisher-Yates shuffle it. A small LCG keeps everything in int range
    // (seed * 75 + 74 < 2^31) and avoids rand(), which pimlang lacks.
    int *order = (int *)malloc(n_nodes * sizeof(int));
    i = 0;
    while (i < n_nodes) {
        order[i] = i;
        i = i + 1;
    }
    int seed = 12345;
    i = n_nodes - 1;
    while (i > 0) {
        seed = (seed * 75 + 74) % 65537;
        int j = seed % (i + 1);
        int tmp = order[i];
        order[i] = order[j];
        order[j] = tmp;
        i = i - 1;
    }

    // link the nodes in shuffled order; next[n] = number of node n's next node
    int *next = (int *)malloc(n_nodes * sizeof(int));
    next[order[n_nodes - 1]] = -1;
    i = 0;
    while (i < n_nodes - 1) {
        nodes[order[i]][0] = nodes[order[i + 1]];
        next[order[i]] = order[i + 1];
        i = i + 1;
    }
    void **head = nodes[order[0]];

    write_list("linked_list.lst", nodes, next, order[0], n_nodes, n_floats_per_node);

    // How fragmented is it? Count links whose next node sits just after the
    // current one in memory (within 256 bytes), as it would in a list linked in
    // allocation order. A shuffled list should have almost none.
    int sequential = 0;
    i = 0;
    while (i < n_nodes - 1) {
        char *cur = (char *)nodes[order[i]];
        char *nxt = (char *)nodes[order[i + 1]];
        if (nxt > cur && nxt - cur < 256) {
            sequential = sequential + 1;
        }
        i = i + 1;
    }
    free(nodes);
    free(order);
    free(next);

    // traverse the list, summing every value
    float sum = 0.0;
    int count = 0;
    void **cur = head;
    while (cur != NULL) {
        float *vals = (float *)cur[1];
        int j = 0;
        while (j < n_floats_per_node) {
            sum = sum + vals[j];
            j = j + 1;
        }
        count = count + 1;
        cur = (void **)cur[0];
    }

    printf("nodes: %d\n", count);
    printf("links to a nearby next node: %d of %d\n", sequential, n_nodes - 1);
    // every value is 1.0, so a full traversal sums to n_nodes * n_floats_per_node
    printf("sum: %f (expected %d)\n", sum, n_nodes * n_floats_per_node);

    // free the list
    cur = head;
    while (cur != NULL) {
        void **nxt = (void **)cur[0];
        free(cur[1]);
        free(cur);
        cur = nxt;
    }
    return 0;
}
