#!/usr/bin/env fish
# A comment
set -gx EDITOR red
set -l items one 'two three' "four $EDITOR"

function greet --description 'Say hello' --argument-names name
    if test -z "$name"
        echo "Hello, stranger" >&2
        return 1
    else if string match -q 'a*' -- $name
        echo (string upper $name)
    else
        printf '%s\n' "Hi $name"
    end
end

function __helper -a one two
    switch $one
        case start 'be*'
            begin
                echo $two[1]
            end
        case '*'
            echo none
    end
end

for item in $items
    greet $item; and echo ok; or echo failed
end

while read -l line
    contains $line $items; and break
end < /etc/hosts

greet world | cat
