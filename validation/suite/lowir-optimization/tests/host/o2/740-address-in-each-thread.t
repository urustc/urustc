Each thread has its own copy of a thread-local variable, so the address of one
is no constant: not an entry of a table in place of the switch, and not the
initial value of a global that a thread's start-up code sets.
