// All operators and statements, and some unusual ones.
// language.txt contains what the C++ version did with them.

module mm
{
    constant c = '1 2 3'
    var count
    var text : string = "start"

    function join(x : string, n) : string =
    {
        text = x + n
        count = count + 1
        return text + count
    }
}

constant ten = 10
constant name = "name"
var vec : vector = '0.5 -1 2'
var total : float
var kept : string

function numbers() =
{
    show(1 + 2 * 3 - 4 / 8)
    show(2 ^ 10)
    show(2 ^ 0.5)
    show(ten % 3)
    show(0 - 7 % 3)
    show(7.5 % 2)
    show(6 & 3)
    show(6 | 3)
    show(1 / 3)
    show(0.1)
    show(16777217)
    show(1.2.3)
    show(3000000000 | 0)
    show(5000000000 % 3)
    show(-5 - 3)
}

function touch() : float =
{
    shows("touched")
    return 1
}

function conditions() =
{
    show(1 < 2)
    show(2 <= 1)
    show(1 > 2)
    show(2 >= 2)
    show(1 == 1)
    show(1 != 1)
    show(!0)
    show(!ten)
    show(!"")
    show(!"a")
    show(!'0 0 0')
    show(!vec)
    show("a" == "a")
    show("a" == "b")
    show("a" != "b")
    show(vec == vec)
    show(vec != mm.c)
    show(show == show)
    show(show != shows)
    show(!show)
    show(1 && 0 || 1)
    show(1 || touch() && 0)
    show(0 && touch())
    show(1 + 1 == 2 && 2 ^ 2 == 4)
}

function vectors() =
{
    showv(vec + mm.c)
    showv(vec - mm.c)
    showv(vec * 2)
    showv(2 * vec)
    showv(vec / 3)
    show(vec * mm.c)
    showv('0 1 0')
    showv('0 0 0')
    showv('0 0 1')
}

function texts() =
{
    shows("a" + "b" + 1 + 1.5 + vec + mm.c)
    shows("line\nline \"quoted\"")
    shows("" + 10000000000)
    shows("" + (1 / 3))
    shows("" + (0 - 0.0000001))
    kept = "kept " + ten
    shows(mm.join(kept, 7) + mm.text)
}

function not_a_number() =
{
    var n = (0 - 2) ^ 0.5
    show(n == 5)
    show(n != 5)
    show(n < 5)
    show(n >= 5)
    show(!n)
    show(n || 0)
    if (n) show(1); else show(2);
    shows("" + n)
}

function factorial(n) : float =
{
    if (n <= 1)
        return n

    return factorial(n - 1) * n
}

function loops() =
{
    var i
    for (i = 1, 4) { total = total + i; show(i) }
    show(total); show(i)

    while (i > 0) { i = i - 2 }
    show(i)

    repeat { i = i + 1; 
        if (i == 2) { show(i) } else if (i == 3) { shows("three") }
    } until (i >= 3)

    { var inner : vector; showv(inner) }
    show(factorial(10))
}

function second(a : string, b : vector, c) : vector =
{
    c = c + 1
    shows(a + c)
    return b * c
}

function nested() =
{
    showv(second("x" + second("y", vec, 1), second("z", mm.c, 2), factorial(4)))
}

function two(a, b) = { }

// the names of the last parameter's parameters replace the names of the first ones
function last_names(a, b, c : void(float x, float y)) = { show(x); show(y); show(c == two) }

function pass() = { last_names(1, 2, two) }

// these stop the script
function zero() = { shows("before"); show(1 / (total - total)); shows("after") }
function endless() = { while (1) { total = total } }
function deep(n) = { deep(n + 1) }
function deeper() = { deep(0) }
function asserted() = {
    assert(ten == 10)
    assert(ten == 11)
}
function parameter() = { badparm(1) }
function outer() = { asserted() }

// the last numbers of two functions
function kept_values() = { show(total); shows(kept); show(mm.count); shows(mm.text) }
