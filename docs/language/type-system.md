# Sistema de tipos

`let` es inmutable y `let mut` permite reasignar. `const` exige inicializador constante. Un nombre puede ocultar otro de un scope exterior, pero no redeclararse en el mismo scope. Leer antes de inicializar es error.

Tipos enteros: `byte` (`i8`), `short` (`i16`), `int` (`i32`) y `long` (`i64`), con overflow comprobado. `float` y `double` son IEEE-754; `decimal` es base 10 exacta. También existen `bool`, `str`, `char` y `void`.

Solo se infiere el tipo local del inicializador. No hay conversiones numéricas implícitas salvo ensanchamiento entre enteros cuando el valor cabe. La aritmética y las comparaciones de orden entre entero y `decimal` promueven el entero a `decimal` (la potencia mixta exige cast). La asignación entero/decimal y todo cambio con tipos binarios requieren `as`; un cast fuera de rango falla. La igualdad requiere tipos iguales. División o módulo por cero fallan. División entera trunca hacia cero.

Los resultados `decimal` usan precisión máxima de 28 cifras significativas, operaciones comprobadas y redondeo bancario (mitad al par) solo cuando sea necesario ajustar escala. Nunca pasan por `float` o `double`.

Precedencia, de mayor a menor: postfix, cast, unarios, potencia (asociativa a derecha), multiplicación/división/módulo, suma/resta, comparación, igualdad, `and`, `or`, asignación (asociativa a derecha).

La suma y resta son asociativas a izquierda: `a + b + c` forma `(a + b) + c`. `0.1dec + 0.2dec * 0.3dec` produce `0.16`; con paréntesis, `(0.1dec + 0.2dec) * 0.3dec` produce `0.09`.

## Arreglos

El tipo `[T]` es un arreglo de tamaño fijo cuyos elementos tienen tipo `T` (`[int]`, `[decimal]`, `[Producto]`, `[[int]]`). Se crea con un literal `[a, b, c]` (al menos un elemento; todos del mismo tipo, `E2018`) o con `[valor; n]`, donde `n` es `int` (`E2017`) y se evalúa una sola vez; en `[[0; 3]; 3]` las tres filas son el mismo arreglo. No existe el literal vacío `[]`: usa `[valor; 0]`.

`a[i]` lee y `a[i] = v` escribe; el índice es `int` (`E2017`) y indexar algo que no es un arreglo es `E2016`. `len(a)` devuelve el tamaño como `int` y `each x in a { ... }` recorre los elementos (`x` es inmutable y `break`/`continue` funcionan). `len` queda reservado como builtin: declarar otro `len` es `E2001`. Pasar algo que no es un arreglo a `len` o a `each` es `E2019`.

Los arreglos son referencias, como los objetos: `let mut b := a;` comparte el mismo arreglo, `==` y `!=` comparan identidad y pasar un arreglo a una función permite modificar sus elementos. Escribir en un elemento exige que la variable raíz sea `let mut` (o un campo `let mut`) y, si no, es `E2003`; los parámetros pueden escribir elementos aunque no puedan reasignarse. `print` y `to_string` no aceptan arreglos.

En ejecución, un índice fuera de rango es `E4006`, un tamaño negativo en `[valor; n]` es `E4007` y superar `RuntimeLimits.array_length` (100 000 elementos por defecto) o `heap_objects` es `E5005`. Los arreglos cuentan como objetos del heap.

`to_string(valor)` acepta `byte`, `short`, `int`, `long` y `decimal` y devuelve `str`. Los enteros se convierten directamente, sin cast a decimal ni pérdida de precisión; los decimales conservan su escala. Por ejemplo, `print(to_string(42));` imprime `42`. Se requiere exactamente un argumento; otros tipos no se aceptan. `print` sigue recibiendo `str`.

`+` entre dos `str` concatena y devuelve un `str` nuevo: `print("total: " + to_string(3));` imprime `total: 3`. No hay conversión implícita: `"n" + 1` es un error `E2004`; usá `to_string`. Los demás operadores aritméticos no aceptan `str`.
