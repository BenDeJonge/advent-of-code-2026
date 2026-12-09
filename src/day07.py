"""Solve the system of linear equations with NumPy.

I really did not want to implement Gaussian elimination or the like in Rust.

See the module docs of src/bin/day08.rs
"""

from dataclasses import dataclass
from typing import Final

import matplotlib.pyplot as plt
import numpy as np

DATA_DAY_07 = "data/day07.txt"
ABS_TOL: Final[float] = 1e-7
CLUE: Final[str] = "X"

@dataclass
class Coefficient:
    name: str
    value: float

@dataclass
class LinEq:
    name: str
    coefficients: list[Coefficient]
    solution: float

xs: list[LinEq] = []
ys: list[LinEq] = []

# Create a system of linear equations.
with open(DATA_DAY_07, "r") as file:
    for row_vector in file.readlines():
        match row_vector.strip().split():
            case [name, "is", coord, "from", source]:
                x, y = coord.split(",")
                # x1 = x3 + v --> [1, 0, -1] [u]
                eq_x = LinEq(
                    name=name,
                    coefficients=[
                        Coefficient(name=name, value=1.0),
                        Coefficient(name=source, value=-1.0)
                    ],
                    solution=float(x),
                )
                eq_y = LinEq(
                    name=name,
                    coefficients=[
                        Coefficient(name=name, value=1.0),
                        Coefficient(name=source, value=-1.0),
                    ],
                    solution=float(y),
                )
                
            case [name, "is", "at", coord]:
                x, y = coord.split(",")
                # x2 = v --> [0, 1, 0] [v]
                eq_x = LinEq(
                    name=name,
                    coefficients=[Coefficient(name=name, value=1.0)],
                    solution=float(x),
                )
                eq_y = LinEq(
                    name=name,
                    coefficients=[Coefficient(name=name, value=1.0)],
                    solution=float(y),
                )
                
            case [name, "is", "between", left, "and", right]:
                # x1 = x2/2 + x3/2 --> [1, -1/2, -1/2] [0]
                eq_x = LinEq(
                    name=name,
                    coefficients=[
                        Coefficient(name=name, value=1.0),
                        Coefficient(name=left, value=-1/2),
                        Coefficient(name=right, value=-1/2),
                    ],
                    solution=0
                )
                eq_y = LinEq(
                    name=name,
                    coefficients=[
                        Coefficient(name=name, value=1.0),
                        Coefficient(name=left, value=-1/2),
                        Coefficient(name=right, value=-1/2),
                    ],
                    solution=0.0
                )

            case _:
                raise ValueError("cannot parse", row_vector)

        xs.append(eq_x)
        ys.append(eq_y)

# Assign one matrix column to every distinct point name.
# x1 - x3 = 5 --> [1, 0, -1] [5]
names = sorted({
    coefficient.name
    for equation in xs
    for coefficient in equation.coefficients
})
indices = {name: index for index, name in enumerate(names)}

# The equations for xs and ys are identical,
# only the right hand side differs.
equations = np.zeros((len(xs), len(indices)))
for row_index, equation in enumerate(xs):
    for coefficient in equation.coefficients:
        index = indices[coefficient.name]
        equations[row_index, index] += coefficient.value

sol_xs = np.array([equation.solution for equation in xs])
sol_ys = np.array([equation.solution for equation in ys])
solutions = np.column_stack((sol_xs, sol_ys))

# Solve with least-squares and verify that the solution falls within
# some absolute tolerance.
solved, _, rank, _ = np.linalg.lstsq(equations, solutions)
if not np.allclose(equations @ solved, solutions, rtol=0, atol=ABS_TOL):
    raise ValueError(f"cannot find consistent solution with {ABS_TOL}")

# Check if the estimation can move while producing another valid solution.
# Use singular value decomposition to decompose the matrix into
# independent direction, ordered from most to least constrained.
location_x = indices[CLUE]
_, _, vh = np.linalg.svd(equations, full_matrices=True)
# Select the unconstrained directions, where each row describes a change
# that leaves every equation unchanged.
nullspace = vh[rank:, :]
# Compute the target point's components in every unconstrained direction
# and measure the combined magnitued. If this is approximately zero,
# the solution is uniquely determined.
if not np.isclose(
    np.linalg.norm(nullspace[:, location_x]), 0, rtol=0, atol=ABS_TOL
):
    raise ValueError(f"{CLUE} is not uniquely determined")

x, y = solved[location_x]
print(f"X: ({x:.10g}, {y:.10g})")