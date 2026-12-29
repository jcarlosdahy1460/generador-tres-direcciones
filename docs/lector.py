"""Traduce el árbol sintáctico. Nunca ejecuta el texto del usuario."""
import ast
import sys

ops = {ast.Add: '+', ast.Sub: '-', ast.Mult: '*', ast.Div: '/', ast.Mod: '%',
       ast.FloorDiv: '//', ast.Eq: '==', ast.NotEq: '!=', ast.Lt: '<',
       ast.LtE: '<=', ast.Gt: '>', ast.GtE: '>='}
code, symbols, names = [], {}, set()
emit = code.append
counter = 0
labels = 0


def fail(node, msg='Construcción fuera del subconjunto de Python admitido'):
    raise ValueError(f'Línea {node.lineno}: {msg} ({type(node).__name__}).')


def temp():
    global counter
    counter += 1
    while f't{counter}' in names:
        counter += 1
    return f't{counter}'


def label():
    global labels
    labels += 1
    return f'L{labels}'


def variable(node, write=False):
    if not isinstance(node, ast.Name):
        fail(node)
    row = symbols.setdefault(node.id, [node.lineno, 0, 0])
    row[0] = min(row[0], node.lineno)
    row[1 if write else 2] += 1
    return node.id


def calc(text):
    t = temp()
    emit(f'{t} = {text}')
    return t


def binary(node, a, op, b):
    if type(op) not in ops:
        fail(node, 'Operador no admitido')
    return calc(f'{a} {ops[type(op)]} {b}')


def expr(n):
    if isinstance(n, ast.Name):
        return variable(n)
    if isinstance(n, ast.Constant):
        if isinstance(n.value, int):
            return str(int(n.value))
        if isinstance(n.value, float):
            return str(n.value)
    if isinstance(n, ast.BinOp):
        return binary(n, expr(n.left), n.op, expr(n.right))
    if isinstance(n, ast.Compare) and len(n.ops) == 1:
        return binary(n, expr(n.left), n.ops[0], expr(n.comparators[0]))
    if isinstance(n, ast.UnaryOp) and isinstance(n.op, (ast.Not, ast.USub)):
        return calc(('not ' if isinstance(n.op, ast.Not) else '- ') + expr(n.operand))
    if isinstance(n, ast.BoolOp):
        # Cortocircuito: conserva el valor del último operando evaluado.
        end = label()
        jump = 'ifFalse' if isinstance(n.op, ast.And) else 'if'
        t = calc(expr(n.values[0]))
        for value in n.values[1:]:
            emit(f'{jump} {t} goto {end}')
            emit(f'{t} = {expr(value)}')
        emit(end + ':')
        return t
    fail(n)


def block(nodes):
    for n in nodes:
        if isinstance(n, ast.Assign) and len(n.targets) == 1:
            emit(f'{variable(n.targets[0], True)} = {expr(n.value)}')
        elif isinstance(n, ast.AugAssign):
            a = variable(n.target)
            emit(f'{variable(n.target, True)} = {binary(n, a, n.op, expr(n.value))}')
        elif isinstance(n, ast.If):
            other, end = label(), label()
            emit(f'ifFalse {expr(n.test)} goto {other}')
            block(n.body)
            if n.orelse:
                emit('goto ' + end)
            emit(other + ':')
            if n.orelse:
                block(n.orelse)
                emit(end + ':')
        elif isinstance(n, ast.While) and not n.orelse:
            start, end = label(), label()
            emit(start + ':')
            emit(f'ifFalse {expr(n.test)} goto {end}')
            block(n.body)
            emit('goto ' + start)
            emit(end + ':')
        elif isinstance(n, ast.For) and not n.orelse:
            r = n.iter
            if not (isinstance(r, ast.Call) and isinstance(r.func, ast.Name)
                    and r.func.id == 'range' and not r.keywords
                    and 1 <= len(r.args) <= 2 and 'range' not in assigned):
                fail(n, 'Usa range(fin) o range(inicio, fin)')
            i = variable(n.target, True)
            cursor = calc(expr(r.args[0]) if len(r.args) == 2 else '0')
            stop = calc(expr(r.args[-1]))
            start, end = label(), label()
            emit(start + ':')
            emit(f'ifFalse {calc(cursor + " < " + stop)} goto {end}')
            emit(f'{i} = {cursor}')
            block(n.body)
            emit(f'{cursor} = {cursor} + 1')
            emit('goto ' + start)
            emit(end + ':')
        elif isinstance(n, ast.Expr) and isinstance(n.value, ast.Call):
            call = n.value
            if not (isinstance(call.func, ast.Name) and call.func.id == 'print'
                    and len(call.args) == 1 and not call.keywords and 'print' not in assigned):
                fail(n, 'Solo se admite print con una expresión numérica')
            emit('print ' + expr(call.args[0]))
        else:
            fail(n)


try:
    tree = ast.parse(sys.stdin.read().lstrip('\ufeff'))
    nodes = list(ast.walk(tree))
    if len(nodes) > 3000:
        raise ValueError('Programa demasiado extenso.')
    names = {n.id for n in nodes if isinstance(n, ast.Name)}
    assigned = {n.id for n in nodes if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)}
    block(tree.body)
    if not code:
        raise ValueError('Escribe una instrucción de Python.')
    print('\n'.join(code))
    print()
    for key in sorted(symbols):
        print(key, *symbols[key], sep='\t')
except SyntaxError as e:
    sys.exit(f'Línea {e.lineno}: sintaxis de Python inválida. {e.msg}')
except (ValueError, RecursionError) as e:
    sys.exit(str(e))

