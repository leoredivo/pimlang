#include <stdbool.h> 
#include <stdlib.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

typedef struct PimLangInterpreter PimLangInterpreter;

typedef struct sequence_context sequence_context;

// All possible kinds of expressions
typedef enum {
    E_FLOAT,
    E_INT,
    E_BOOL,
    E_VAR,
    E_INDEX,
    E_ADD,
    E_SUB,
    E_MUL,
    E_DIV,
    E_LESS,
    E_EQ,
    E_FLOOR,
    E_CEIL,
    E_MOD,
    E_ABS
} ExprKind;


typedef float FloatLiteral;
typedef bool BoolLiteral;
typedef int NumberLiteral;

typedef enum Type {
    FLOAT,
    INT,
    BOOL,
} Type;

typedef struct {
    Type type;
    union {
        FloatLiteral f;
        BoolLiteral b;
        NumberLiteral i;
    };
} Literal;



typedef struct {
    char* name;
    Literal val;
} variable_store;

typedef enum {
    SEQUENCE,
    SETVAR,
    INPUT,
    OUTPUT,
    IF,
    WHILE,
    GETADDR,
    DEREFERENCE,
    NEARADD,
    NEARMUL,
    NEARDOT,
    NEARCHASE
} pimlang_func;

typedef struct Expr {
    // what kind of expression is it
    ExprKind kind;

    // Can be one of these things:
    union {
        Literal lit;  // E_FLOAT, E_INT, E_BOOL
        char *name; // E_VAR

        struct {
            char *name;
            struct Expr *idx;
        } index;    // E_INDEX: name[idx]

        struct {
            struct Expr *lhs, *rhs;
        } ops; // E_ADD, E_SUB, E_MUL, E_DIV, E_LESS, E_EQ, E_MOD

        struct Expr *arg;   // E_FLOOR, E_CEIL, E_ABS
    };

} Expr;


// type definitions for function signature of SetVar and Sequence. 
// Called setvar_signature and sequence_signature. Used to cast void* function
// pointers to the correct type before using the function pointers to call the
// function.
typedef void(*setvar_signature)(PimLangInterpreter* interpreter, char* v, Expr *exp);

typedef void (*sequence_signature)(PimLangInterpreter *interpreter, void* prog1, void* prog2, void *prog1_args, void* prog2_args, pimlang_func prog1_func, pimlang_func prog2_func);



struct PimLangInterpreter{
    variable_store* interpreter_variable_store;
    int interpreter_variable_store_capacity;
    int interpreter_variable_store_index;
};

typedef struct {
    PimLangInterpreter* interpreter;
    char* v;
    Expr *exp;
} setvar_context;

FloatLiteral as_float(Literal lit) {
    if (lit.type == INT) {
        return (FloatLiteral)lit.i;
    }
    if (lit.type == FLOAT) {
        return lit.f;
    }
    printf("as_float expects a number!\n");
    exit(1);
}

Literal lookup(PimLangInterpreter *interpreter, char *name) {
    for (int i = interpreter->interpreter_variable_store_index - 1; i >= 0; i--) {
        if (strcmp(interpreter->interpreter_variable_store[i].name, name) == 0) {
            return interpreter->interpreter_variable_store[i].val;
        }
    }
    printf("undefined variable '%s'!\n", name);
    exit(1);
}


// evaluates an expression
Literal eval(PimLangInterpreter *interpreter, Expr *exp) {
    Literal result;
    Literal lhs, rhs;

    switch (exp->kind) {
        case E_FLOAT:
        case E_INT:
        case E_BOOL:
            return exp->lit;

        case E_VAR:
            return lookup(interpreter, exp->name);

        case E_INDEX:
            // TODO
            printf("arrays not implemented\n");
            exit(1);
        
        case E_ADD:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            if (lhs.type == INT && rhs.type == INT) {
                result.type = INT;
                result.i = lhs.i + rhs.i;
                return result;
            }
            result.type = FLOAT;
            result.f = as_float(lhs) + as_float(rhs);
            return result;
            
        case E_SUB:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            if (lhs.type == INT && rhs.type == INT) {
                result.type = INT;
                result.i = lhs.i - rhs.i;
                return result;
            }
            result.type = FLOAT;
            result.f = as_float(lhs) - as_float(rhs);
            return result;

        case E_MUL:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            if (lhs.type == INT && rhs.type == INT) {
                result.type = INT;
                result.i = lhs.i * rhs.i;
                return result;
            }
            result.type = FLOAT;
            result.f = as_float(lhs) * as_float(rhs);
            return result;

        case E_DIV:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            if (lhs.type == INT && rhs.type == INT) {
                result.type = INT;
                result.i = lhs.i / rhs.i;
                return result;
            }
            result.type = FLOAT;
            result.f = as_float(lhs) / as_float(rhs);
            return result;

        case E_LESS:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            result.type = BOOL;
            if (lhs.type == INT && rhs.type == INT) {
                result.b = lhs.i < rhs.i;
                return result;
            }
            result.b = as_float(lhs) < as_float(rhs);
            return result;

        case E_EQ:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            result.type = BOOL;
            if (lhs.type == BOOL && rhs.type == BOOL) {
                result.b = lhs.b == rhs.b;
                return result;
            }
            if (lhs.type == INT && rhs.type == INT) {
                result.b = lhs.i == rhs.i;
                return result;
            }
            result.b = as_float(lhs) == as_float(rhs);
            return result;

        case E_FLOOR:
            lhs = eval(interpreter, exp->arg);

            if (lhs.type == FLOAT) {
                result.type = FLOAT;
                result.f = floorf(lhs.f);
                return result;
            }
            printf("floor has to be float\n");
            exit(1);

        case E_CEIL:
            lhs = eval(interpreter, exp->arg);

            if (lhs.type == FLOAT) {
                result.type = FLOAT;
                result.f = ceilf(lhs.f);
                return result;
            }
            printf("ceil has to be float\n");
            exit(1);
        case E_MOD:
            lhs = eval(interpreter, exp->ops.lhs);
            rhs = eval(interpreter, exp->ops.rhs);

            result.type = INT;
            if (lhs.type == INT && rhs.type == INT) {
                result.i = lhs.i % rhs.i;
                return result;
            }
            printf("Modulo must take 2 ints\n");
            exit(1);

        case E_ABS:
            lhs = eval(interpreter, exp->arg);

            if (lhs.type == INT) {
                result.type = INT;
                result.i = abs(lhs.i);
                return result;
            }
            if (lhs.type == FLOAT) {
                result.type = FLOAT;
                result.f = fabs(lhs.f);
                return result;
            }
            printf("abs has to be float or int\n");
            exit(1);
        
        default:
            printf("eval: unknown expression kind\n");
            exit(1);

    }
}

void manage_variable_store(PimLangInterpreter *interpreter) {
    interpreter -> interpreter_variable_store_index++;
    // increase size of the variable store if necessary
    if (interpreter->interpreter_variable_store_index == interpreter->interpreter_variable_store_capacity) {
        interpreter->interpreter_variable_store_capacity += 5;
        interpreter->interpreter_variable_store = realloc(interpreter->interpreter_variable_store, interpreter-> interpreter_variable_store_capacity * sizeof(variable_store));
    }
}


void SetVar(PimLangInterpreter* interpreter, char* v, Expr *exp) {
    Literal eval_lit = eval(interpreter, exp);

    // If var already exists update the current var
    for (int i = 0; i < interpreter->interpreter_variable_store_index; i++) {
        if (strcmp(interpreter->interpreter_variable_store[i].name, v) == 0) {
            interpreter->interpreter_variable_store[i].val = eval_lit;
            return;
        }
    }

    // var doesn't exist so add it
    interpreter->interpreter_variable_store[interpreter->interpreter_variable_store_index] = (variable_store) { v, eval_lit };
    manage_variable_store(interpreter);
}

PimLangInterpreter init_pimlang_interpreter() {
    PimLangInterpreter interpreter = {
        .interpreter_variable_store_capacity = 5,
        .interpreter_variable_store_index = 0,
        .interpreter_variable_store = malloc(5 * sizeof(variable_store))
    };
    return interpreter;
}

void free_pimlang_interpreter(PimLangInterpreter *interpreter) {
    free(interpreter -> interpreter_variable_store);
}



// This should probably wrap execute
void interpret(PimLangInterpreter *interpreter, void* pimlang_prog){}

struct sequence_context{
    PimLangInterpreter *interpreter;
    void *prog1;
    void *prog2;
    void *prog1_args;
    void *prog2_args;
    pimlang_func prog1_func;
    pimlang_func prog2_func;

};

// For each case, cast the void* function pointer to the correct function type,
// extract the arguments to the function by casting prog_args to the correct
// ..._context type, 
void execute(PimLangInterpreter *interpreter, void* prog, void* prog_args, pimlang_func prog_signature){
    switch (prog_signature) {
        case SEQUENCE:{
            sequence_signature typed_prog = (sequence_signature) prog;
            sequence_context sequence_args;
            sequence_args = *(sequence_context*) prog_args;
            typed_prog(sequence_args.interpreter, sequence_args.prog1, sequence_args.prog2, sequence_args.prog1_args, sequence_args.prog2_args, sequence_args.prog1_func, sequence_args.prog2_func);
            break;
        }
        case SETVAR:{
            setvar_signature typed_prog = (setvar_signature) prog;
            setvar_context setvar_args = *(setvar_context*) prog_args;
            typed_prog(setvar_args.interpreter, setvar_args.v, setvar_args.exp);
            break;
        }
        case INPUT:{
            break;
        }
        case OUTPUT:{
            break;
        }
        case IF:{
            break;
        }
        case WHILE:{
            break;
        }
        case GETADDR:{
            break;
        }
        case DEREFERENCE:{
            break;
        }
        case NEARADD:{
            break;
        }
        case NEARMUL:{
            break;
        }
        case NEARDOT:{
            break;
        }
        case NEARCHASE:{
            break;
        }

    }

}



void Sequence(PimLangInterpreter *interpreter, void* prog1, void* prog2, void *prog1_args, void* prog2_args, pimlang_func prog1_func, pimlang_func prog2_func){
    execute(interpreter, prog1, prog1_args, prog1_func);
    execute(interpreter, prog2, prog2_args, prog2_func);
}

int main(void) {
    // This is a quick and dirty test to check if Add, Sequence, and SetVar
    // work. The uncommented Sequence corresponds to the following C code:
    // int a = 3;
    // float b = 4.5;
    // float c = 3 + 4.5;

    // The commented Sequence below corresponds to the following C code:
    // Sequence(&interpreter, SetVar, SetVar, &ctx1, &ctx2, SETVAR, SETVAR);

    // int a = 3;
    // float b = 4.5;

    Expr e3 = {.kind = E_INT, .lit = {.type = INT, .i = 3}};
    Expr e4o5 = {.kind = E_FLOAT, .lit = {.type = FLOAT, .f = 4.5}};
    Expr a = {.kind = E_VAR, .name = "a"};
    Expr b = {.kind = E_VAR, .name = "b"};
    Expr add = {.kind = E_ADD, .ops = {&a, &b}};

    PimLangInterpreter interpreter = init_pimlang_interpreter();

    setvar_context ctx1 = { &interpreter, "a", &e3}; // a = 3
    setvar_context ctx2 = { &interpreter, "b", &e4o5}; // b = 4.5
    setvar_context ctx3 = { &interpreter, "c", &add}; // c = a + b

    sequence_context s12 = { &interpreter, SetVar, SetVar, &ctx1, &ctx2, SETVAR, SETVAR };
    Sequence(&interpreter, Sequence, SetVar, &s12, &ctx3, SEQUENCE, SETVAR);
    Literal c = lookup(&interpreter, "c");
    printf("c: %f\n", c.f);

    free_pimlang_interpreter(&interpreter);
}