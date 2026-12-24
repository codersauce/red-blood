#!/usr/bin/env python3
"""Module docstring
over two lines."""
from __future__ import annotations
import os, sys as system

LIMIT = 10_000
NAMES: dict[str, int] = {"é": 1, 'b': 0x1F}


class Reader(object):
    """Reads things."""

    size: int = 3

    def __init__(self, path: str, *args, mode="r", **kwargs) -> None:
        self.path = path  # the path
        self._lines = [line.strip() for line in open(path) if line]

    @property
    def first(self):
        return self._lines[0] if self._lines else None

    @staticmethod
    async def fetch(url):
        async with session.get(url) as reply:
            return await reply.text()


def outer(a, b=(1, 2), /, c=None, *, d):
    def inner(x):
        nonlocal a
        yield x + a
    try:
        for i in range(10):
            if i % 2 == 0 and not a:
                continue
            elif i > 5 or a is None:
                break
            else:
                print(f"{i:>4} {a!r} {'nested'}", end="\n")
    except (ValueError, KeyError) as error:
        raise RuntimeError("bad\tvalue") from error
    finally:
        del b
    return lambda x: x ** 2, inner


match system.argv:
    case [_, "go", *rest]:
        outer(1, d=True)
    case _:
        assert False, r"raw\n"
