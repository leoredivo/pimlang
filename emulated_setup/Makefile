CC = gcc
CFLAGS = -O3 -g -march=native -Wall -Werror

TARGETS = pim_add add pim_chase chase

all: $(TARGETS)

pim_add: pim_add.o pim_ops.o
	$(CC) $(CFLAGS) -o $@ $^ -lnuma -lm

pim_chase: pim_chase.o pim_ops.o
	$(CC) $(CFLAGS) -o $@ $^ -lnuma -lm

add: add.o
	$(CC) $(CFLAGS) -o $@ $^ -lnuma -lm

chase: chase.o
	$(CC) $(CFLAGS) -o $@ $^ -lnuma -lm

pim_add.o: pim_add.c pim_ops.h timer.h
pim_chase.o: pim_chase.c pim_ops.h timer.h
pim_ops.o: pim_ops.c pim_ops.h
add.o: add.c timer.h
chase.o: chase.c timer.h

clean:
	rm -f $(TARGETS) *.o