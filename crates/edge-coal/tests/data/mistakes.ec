// Mistakes, and how the compiler continues after them.
// mistakes.txt contains what the C++ version wrote.

nonsense
var
var a : integer
var b = "text"
var c : string = 5
var d = a
constant e
constant f = 1
constant f = 2
constant f = "three"
var name_which_is_much_too_long_because_it_has_more_than_sixty_three_letters
var s = "no end
var t = "\q"
var v : vector = '1 2 3 4'
var ok = -5

function f1( = { }
function f2(x, x) = { }
function f3() = {
    return 1
}
function f4() : float = {
    return
}
function f5() : float = {
    return "a"
}
function f6() : float = {
    ok = 1
}

var after = 1

function g1() =
{
    missing = 1
    f = 3
    ok = "a"
    ok = ok + '1 2 3'
    ok = 1 + "a"
    ok = !
    ok + 1
    ok(1)
    g2()
    function inner() = { }
    constant inner = 1
    for (none = 1, 2) ok = 1
    for (ok = "a", 2) ok = 1
    for (ok = 1, "a") ok = 1
    ok = '1 2 3'.x
    ok = ok.x
    ok = mod.none
    ok = @
    show(1, 2)
    show("a")
    show()
    shows(")")
    ok = ok -5
    ok = 1; ok = 2 ok = 3
}

module mod
{
    nonsense
    var inside = 1
    module again { }
}

module mod
{
    function use_it() : float = {
        return inside
    }
}

function last() = { show(mod.use_it()); show(mod.inside) }
