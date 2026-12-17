! Replays the fixtures of the repository through the Fortran binding.
! Run from fortran/: the data files are ../tests/fixtures and ../tests/data.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_padic
  implicit none

  integer, parameter :: i16 = selected_int_kind(38)
  type :: str
    character(:), allocatable :: s
  end type str

  integer :: failures = 0

  ! Given every fixture row, when the binding runs it, then value or error agrees.
  call replay_file('../tests/fixtures/exact.tsv', 4315)
  call replay_file('../tests/data/factorial.tsv', 1)
  call replay_file('../tests/data/unit_power.tsv', 1)
  call replay_file('../tests/data/nth_root.tsv', 1)
  call replay_file('../tests/data/hilbert.tsv', 1)
  call replay_file('../tests/data/quadratic_form.tsv', 1)
  call replay_file('../tests/data/mahler.tsv', 1)
  call replay_file('../tests/data/general_hensel.tsv', 1)
  call replay_file('../tests/data/newton.tsv', 1)
  call replay_file('../tests/data/roots_in_zp.tsv', 1)
  call check_helpers()

  if (failures > 0) then
    print '(a,i0)', 'replay: failures: ', failures
    error stop 1
  end if
  print '(a)', 'replay: all rows agree'

contains

  subroutine expect(good, what)
    logical, intent(in) :: good
    character(*), intent(in) :: what
    if (good) return
    failures = failures + 1
    if (failures <= 20) print '(2a)', 'FAIL: ', what
  end subroutine

  ! The parts of text between the delimiter.
  function split(text, delimiter) result(parts)
    character(*), intent(in) :: text
    character, intent(in) :: delimiter
    type(str), allocatable :: parts(:)
    integer :: i, n, start, k
    n = 1
    do i = 1, len(text)
      if (text(i:i) == delimiter) n = n + 1
    end do
    allocate (parts(n))
    start = 1
    k = 1
    do i = 1, len(text)
      if (text(i:i) /= delimiter) cycle
      parts(k)%s = text(start:i - 1)
      start = i + 1
      k = k + 1
    end do
    parts(k)%s = text(start:)
  end function

  ! The items of a ';' list; '-' and '' are the empty list.
  function list(text) result(parts)
    character(*), intent(in) :: text
    type(str), allocatable :: parts(:)
    if (text == '-' .or. text == '') then
      allocate (parts(0))
    else
      parts = split(text, ';')
    end if
  end function

  integer(i16) function wide(text)
    character(*), intent(in) :: text
    integer :: status
    read (text, *, iostat=status) wide
    if (status /= 0) then
      print '(2a)', 'bad integer: ', text
      error stop 1
    end if
  end function

  ! The low 64 bits of the number; this keeps the bits of unsigned values.
  integer(c_int64_t) function i8(text)
    character(*), intent(in) :: text
    type(rm_padic_int128) :: n
    n = i128(text)
    i8 = n%lo
  end function

  integer(c_int32_t) function i4(text)
    character(*), intent(in) :: text
    i4 = int(i8(text), c_int32_t)
  end function

  type(rm_padic_int128) function i128(text)
    character(*), intent(in) :: text
    i128 = transfer(wide(text), i128)
  end function

  function num(n) result(text)
    integer(c_int64_t), intent(in) :: n
    character(:), allocatable :: text
    character(48) :: buffer
    write (buffer, '(i0)') n
    text = trim(buffer)
  end function

  function num128(n) result(text)
    type(rm_padic_int128), intent(in) :: n
    character(:), allocatable :: text
    character(48) :: buffer
    write (buffer, '(i0)') transfer(n, 0_i16)
    text = trim(buffer)
  end function

  ! Decimal text of bits that C reads as unsigned.
  function unum(n) result(text)
    integer(c_int64_t), intent(in) :: n
    character(:), allocatable :: text
    text = num128(rm_padic_int128_from_u64(n))
  end function

  function unum128(n) result(text)
    type(rm_padic_int128), intent(in) :: n
    character(:), allocatable :: text
    integer(i16) :: v, tenth
    character(48) :: buffer
    v = transfer(n, 0_i16)
    if (v >= 0) then
      text = num128(n)
      return
    end if
    tenth = shiftr(v, 1) / 5_i16
    write (buffer, '(i0,i0)') tenth, v - tenth * 10_i16
    text = trim(buffer)
  end function

  type(rm_padic_value) function value_of(p, text) result(x)
    integer(c_int64_t), intent(in) :: p
    character(*), intent(in) :: text
    type(str), allocatable :: at(:), parts(:)
    at = split(text, '@')
    parts = split(at(1)%s, ':')
    x%p = p
    if (size(at) > 1) x%p = i8(at(2)%s)
    x%val = i4(parts(1)%s)
    x%unit = i8(parts(2)%s)
    x%prec = i4(parts(3)%s)
  end function

  function values_of(p, items) result(x)
    integer(c_int64_t), intent(in) :: p
    type(str), intent(in) :: items(:)
    type(rm_padic_value), allocatable :: x(:)
    integer :: i
    allocate (x(size(items)))
    do i = 1, size(items)
      x(i) = value_of(p, items(i)%s)
    end do
  end function

  function integers(items) result(n)
    type(str), intent(in) :: items(:)
    integer(c_int64_t), allocatable :: n(:)
    integer :: i
    allocate (n(size(items)))
    do i = 1, size(items)
      n(i) = i8(items(i)%s)
    end do
  end function

  function show(x) result(text)
    type(rm_padic_value), intent(in) :: x
    character(:), allocatable :: text
    text = num(int(x%val, c_int64_t)) // ':' // num(x%unit) // ':' // num(int(x%prec, c_int64_t))
  end function

  ! The integer p^val * unit of a root known modulo p^prec.
  function residue(x, prec) result(text)
    type(rm_padic_value), intent(in) :: x
    integer(c_int32_t), intent(in) :: prec
    character(:), allocatable :: text
    call expect(x%val + x%prec == prec, 'root precision')
    text = num(x%unit * x%p**x%val)
  end function

  subroutine add_item(text, item)
    character(:), allocatable, intent(inout) :: text
    character(*), intent(in) :: item
    if (len(text) > 0) text = text // ';'
    text = text // item
  end subroutine

  ! Compare one call with its row. names are the C argument names in order.
  subroutine judge(where, error, want, names, code, got, detail)
    character(*), intent(in) :: where, error, want, names, got
    integer(c_int32_t), intent(in) :: code
    type(rm_padic_error_detail), intent(in) :: detail
    type(str), allocatable :: arguments(:)
    integer :: i, kind, position
    character(:), allocatable :: field, expected
    if (error == '-') then
      expected = want
      if (expected == '-') expected = ''
      call expect(code == RM_PADIC_OK .and. got == expected, where // ' got ' // got // ' code ' // num(int(code, c_int64_t)))
      return
    end if
    kind = RM_PADIC_NO_VALUE
    position = 0
    if (index(error, 'InvalidInput:') == 1) then
      kind = RM_PADIC_INVALID_INPUT
      field = error(14:)
      arguments = split(names, ' ')
      do i = 1, size(arguments)
        if (arguments(i)%s == field) position = i
      end do
      call expect(rm_padic_text(detail%field) == field, where // ' detail field')
    end if
    call expect(code == kind + 256 * position .and. detail%code == code, where // ' code ' // num(int(code, c_int64_t)))
    call expect(rm_padic_error_kind(code) == kind, where // ' kind')
  end subroutine

  subroutine replay_file(path, least)
    character(*), intent(in) :: path
    integer, intent(in) :: least
    character(8192) :: line
    integer :: unit, status, rows
    open (newunit=unit, file=path, status='old', action='read')
    rows = 0
    do
      read (unit, '(a)', iostat=status) line
      if (status /= 0) exit
      if (line(1:1) == '#' .or. index(line, 'function' // achar(9)) == 1) cycle
      rows = rows + 1
      call run_row(split(trim(line), achar(9)), path // ' row ' // num(int(rows, c_int64_t)) // ' ' // trim(line(1:80)))
    end do
    close (unit)
    call expect(rows >= least, path // ': too few rows')
    print '(3a,i0)', 'replay: ', path, ' rows ', rows
  end subroutine

  subroutine run_row(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    select case (c(1)%s)
    case ('factorial_unit', 'factorial_padic', 'binomial_padic')
      call run_factorial(c, where)
    case ('principal_unit', 'unit_power', 'principal_root', 'nth_root', 'is_nth_power', 'nth_root_count')
      call run_root(c, where)
    case ('hilbert_symbol', 'square_class', 'form_discriminant', 'hasse_invariant', 'is_isotropic')
      call run_form(c, where)
    case ('mahler_coefficients', 'mahler_values', 'hensel_lift_general', 'newton_polygon', 'root_valuations', 'roots_in_zp')
      call run_polynomial(c, where)
    case default
      call run_exact(c, where)
    end select
  end subroutine

  ! Columns of exact.tsv: function case p args error o x.
  subroutine run_exact(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    type(str), allocatable :: a(:)
    type(rm_padic_value) :: x, out
    type(rm_padic_value), allocatable :: roots(:)
    type(rm_padic_error_detail) :: d
    type(rm_padic_int128) :: top, bottom
    integer(c_int64_t), allocatable :: cs(:), ns(:)
    integer(c_int64_t) :: p, big
    integer(c_int32_t) :: code, small
    integer(c_size_t) :: count, n, i
    character(:), allocatable :: got, names
    p = i8(c(3)%s)
    a = list(c(4)%s)
    got = ''
    count = 0
    small = 0
    big = 0
    names = 'x out'
    select case (c(1)%s)
    case ('add', 'sub', 'mul', 'div')
      names = 'a b out'
      x = value_of(p, a(1)%s)
      select case (c(1)%s)
      case ('add')
        code = rm_padic_add(x, value_of(p, a(2)%s), out, d)
      case ('sub')
        code = rm_padic_sub(x, value_of(p, a(2)%s), out, d)
      case ('mul')
        code = rm_padic_mul(x, value_of(p, a(2)%s), out, d)
      case default
        code = rm_padic_div(x, value_of(p, a(2)%s), out, d)
      end select
      got = show(out)
    case ('neg', 'inverse', 'sqrt', 'log', 'exp', 'morita_gamma', 'pow')
      x = value_of(p, a(1)%s)
      select case (c(1)%s)
      case ('neg')
        code = rm_padic_neg(x, out, d)
      case ('inverse')
        code = rm_padic_inverse(x, out, d)
      case ('sqrt')
        code = rm_padic_sqrt(x, out, d)
      case ('log')
        code = rm_padic_log(x, out, d)
      case ('exp')
        code = rm_padic_exp(x, out, d)
      case ('morita_gamma')
        code = rm_padic_morita_gamma(x, out, d)
      case default
        names = 'x e out'
        code = rm_padic_pow(x, i8(a(2)%s), out, d)
      end select
      got = show(out)
    case ('is_square')
      code = rm_padic_is_square(value_of(p, a(1)%s), small, d)
      got = num(int(small, c_int64_t))
    case ('teichmuller')
      names = 'p a prec out'
      code = rm_padic_teichmuller(p, i8(a(1)%s), i4(a(2)%s), out, d)
      got = show(out)
    case ('from_integer')
      names = 'p n prec out'
      code = rm_padic_from_integer(p, i128(a(1)%s), i4(a(2)%s), out, d)
      got = show(out)
      if (c(5)%s == '-') call check_constructor(p, out, where)
    case ('from_rational')
      names = 'p num den prec out'
      code = rm_padic_from_rational(p, i128(a(1)%s), i128(a(2)%s), i4(a(3)%s), out, d)
      got = show(out)
    case ('valuation')
      names = 'p n out'
      code = rm_padic_valuation(p, i128(a(1)%s), small, d)
      got = num(int(small, c_int64_t))
    case ('rational_valuation')
      names = 'p num den out'
      code = rm_padic_rational_valuation(p, i128(a(1)%s), i128(a(2)%s), small, d)
      got = num(int(small, c_int64_t))
    case ('factorial_valuation')
      names = 'p n out'
      code = rm_padic_factorial_valuation(p, i8(a(1)%s), big, d)
      got = unum(big)
    case ('binomial_valuation')
      names = 'p n k out'
      code = rm_padic_binomial_valuation(p, i8(a(1)%s), i8(a(2)%s), big, d)
      got = unum(big)
    case ('padic_abs')
      names = 'p num den out_num out_den'
      code = rm_padic_padic_abs(p, i128(a(1)%s), i128(a(2)%s), top, bottom, d)
      got = unum128(top) // ';' // unum128(bottom)
    case ('to_rational')
      names = 'x out_num out_den'
      code = rm_padic_to_rational(value_of(p, a(1)%s), top, bottom, d)
      got = num128(top) // ';' // num128(bottom)
    case ('digits')
      names = 'x out out_len count'
      n = int(i8(a(2)%s), c_size_t)
      allocate (ns(n))
      code = rm_padic_digits(value_of(p, a(1)%s), ns, n, count, d)
      do i = 1, count
        call add_item(got, num(ns(i)))
      end do
    case ('from_digits')
      names = 'p val digits digits_len out'
      cs = integers(a(2:))
      code = rm_padic_from_digits(p, i4(a(1)%s), cs, size(cs, kind=c_size_t), out, d)
      got = show(out)
    case ('roots_mod_p')
      names = 'p coeffs coeffs_len out out_len count'
      n = int(i8(a(1)%s), c_size_t)
      allocate (ns(n))
      cs = integers(a(2:))
      code = rm_padic_roots_mod_p(p, cs, size(cs, kind=c_size_t), ns, n, count, d)
      do i = 1, count
        call add_item(got, num(ns(i)))
      end do
    case ('hensel_lift')
      names = 'p coeffs coeffs_len a0 prec out'
      cs = integers(a(3:))
      code = rm_padic_hensel_lift(p, cs, size(cs, kind=c_size_t), i8(a(1)%s), i4(a(2)%s), out, d)
      got = show(out)
    case ('simple_roots')
      names = 'p coeffs coeffs_len prec out out_len count'
      n = int(i8(a(2)%s), c_size_t)
      allocate (roots(n))
      cs = integers(a(3:))
      code = rm_padic_simple_roots(p, cs, size(cs, kind=c_size_t), i4(a(1)%s), roots, n, count, d)
      do i = 1, count
        call add_item(got, show(roots(i)))
      end do
    case default
      call expect(.false., 'unknown function ' // where)
      return
    end select
    call judge(where, c(5)%s, c(6)%s, names, code, got, d)
  end subroutine

  ! Given a value of from_integer, when new or zero builds it, then the fields agree.
  subroutine check_constructor(p, x, where)
    integer(c_int64_t), intent(in) :: p
    type(rm_padic_value), intent(in) :: x
    character(*), intent(in) :: where
    type(rm_padic_value) :: out
    integer(c_int32_t) :: code
    if (x%unit == 0) then
      code = rm_padic_zero(p, x%val, out)
    else
      code = rm_padic_new(p, x%val, x%unit, x%prec, out)
    end if
    call expect(code == RM_PADIC_OK .and. show(out) == show(x) .and. out%p == p, 'constructor ' // where)
  end subroutine

  ! Columns: function p n k prec error o.
  subroutine run_factorial(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    type(rm_padic_value) :: out
    type(rm_padic_error_detail) :: d
    integer(c_int32_t) :: code
    character(:), allocatable :: names
    names = 'p n prec out'
    select case (c(1)%s)
    case ('factorial_unit')
      code = rm_padic_factorial_unit(i8(c(2)%s), i8(c(3)%s), i4(c(5)%s), out, d)
    case ('factorial_padic')
      code = rm_padic_factorial_padic(i8(c(2)%s), i8(c(3)%s), i4(c(5)%s), out, d)
    case default
      names = 'p n k prec out'
      code = rm_padic_binomial_padic(i8(c(2)%s), i8(c(3)%s), i8(c(4)%s), i4(c(5)%s), out, d)
    end select
    call judge(where, c(6)%s, c(7)%s, names, code, show(out), d)
  end subroutine

  ! Columns: function case p x arg error o.
  subroutine run_root(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    type(rm_padic_value) :: x, out
    type(rm_padic_error_detail) :: d
    integer(c_int64_t) :: p, count
    integer(c_int32_t) :: code, flag
    character(:), allocatable :: names, got
    p = i8(c(3)%s)
    x = value_of(p, c(4)%s)
    flag = 0
    count = 0
    names = 'x n out'
    select case (c(1)%s)
    case ('principal_unit')
      names = 'x out'
      code = rm_padic_principal_unit(x, out, d)
      got = show(out)
    case ('unit_power')
      names = 'x a out'
      code = rm_padic_unit_power(x, value_of(p, c(5)%s), out, d)
      got = show(out)
    case ('principal_root')
      code = rm_padic_principal_root(x, i8(c(5)%s), out, d)
      got = show(out)
    case ('nth_root')
      code = rm_padic_nth_root(x, i8(c(5)%s), out, d)
      got = show(out)
    case ('is_nth_power')
      code = rm_padic_is_nth_power(x, i8(c(5)%s), flag, d)
      got = num(int(flag, c_int64_t))
    case default
      names = 'p n out'
      code = rm_padic_nth_root_count(p, i8(c(5)%s), count, d)
      got = num(count)
    end select
    call judge(where, c(6)%s, c(7)%s, names, code, got, d)
  end subroutine

  ! Hilbert columns: function case p args error o. Form columns: function p diag error o.
  subroutine run_form(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    type(rm_padic_value), allocatable :: x(:)
    type(rm_padic_error_detail) :: d
    type(rm_padic_int128) :: class
    integer(c_int32_t) :: code, flag
    flag = 0
    select case (c(1)%s)
    case ('hilbert_symbol')
      x = values_of(i8(c(3)%s), list(c(4)%s))
      code = rm_padic_hilbert_symbol(x(1), x(2), flag, d)
      call judge(where, c(5)%s, c(6)%s, 'a b out', code, num(int(flag, c_int64_t)), d)
    case ('square_class')
      x = values_of(i8(c(3)%s), list(c(4)%s))
      code = rm_padic_square_class(x(1), class, d)
      call judge(where, c(5)%s, c(6)%s, 'x out', code, num128(class), d)
    case ('form_discriminant')
      x = values_of(i8(c(2)%s), list(c(3)%s))
      code = rm_padic_form_discriminant(x, size(x, kind=c_size_t), class, d)
      call judge(where, c(4)%s, c(5)%s, 'diag diag_len out', code, num128(class), d)
    case ('hasse_invariant')
      x = values_of(i8(c(2)%s), list(c(3)%s))
      code = rm_padic_hasse_invariant(x, size(x, kind=c_size_t), flag, d)
      call judge(where, c(4)%s, c(5)%s, 'diag diag_len out', code, num(int(flag, c_int64_t)), d)
    case default
      x = values_of(i8(c(2)%s), list(c(3)%s))
      code = rm_padic_is_isotropic(x, size(x, kind=c_size_t), flag, d)
      call judge(where, c(4)%s, c(5)%s, 'diag diag_len out', code, trim(merge('true ', 'false', flag /= 0)), d)
    end select
  end subroutine

  subroutine run_polynomial(c, where)
    type(str), intent(in) :: c(:)
    character(*), intent(in) :: where
    type(rm_padic_value) :: out
    type(rm_padic_value), allocatable :: values(:), results(:)
    type(rm_padic_vertex), allocatable :: vertices(:)
    type(rm_padic_root_valuation), allocatable :: slopes(:)
    type(rm_padic_error_detail) :: d
    integer(c_int64_t), allocatable :: cs(:)
    integer(c_int64_t) :: p
    integer(c_int32_t) :: code, prec
    integer(c_size_t) :: n, count, i
    character(:), allocatable :: got, names, text
    p = i8(c(3)%s)
    got = ''
    count = 0
    select case (c(1)%s)
    case ('mahler_coefficients', 'mahler_values')
      ! function case p out_len args error o
      n = int(i8(c(4)%s), c_size_t)
      values = values_of(p, list(c(5)%s))
      allocate (results(n))
      if (c(1)%s == 'mahler_coefficients') then
        names = 'values len out out_len count'
        code = rm_padic_mahler_coefficients(values, size(values, kind=c_size_t), results, n, count, d)
      else
        names = 'coeffs len out out_len count'
        code = rm_padic_mahler_values(values, size(values, kind=c_size_t), results, n, count, d)
      end if
      do i = 1, count
        call add_item(got, show(results(i)))
      end do
      call judge(where, c(6)%s, c(7)%s, names, code, got, d)
    case ('hensel_lift_general')
      ! function case p coeffs a0 k prec error residue
      cs = integers(list(c(4)%s))
      prec = i4(c(7)%s)
      code = rm_padic_hensel_lift_general(p, cs, size(cs, kind=c_size_t), i8(c(5)%s), i4(c(6)%s), prec, out, d)
      if (code == 0) got = residue(out, prec)
      call judge(where, c(8)%s, c(9)%s, 'p coeffs coeffs_len a0 k prec out', code, got, d)
    case ('roots_in_zp')
      ! function case p coeffs prec out_len error o
      cs = integers(list(c(4)%s))
      prec = i4(c(5)%s)
      n = int(i8(c(6)%s), c_size_t)
      allocate (results(n))
      code = rm_padic_roots_in_zp(p, cs, size(cs, kind=c_size_t), prec, results, n, count, d)
      do i = 1, count
        call add_item(got, residue(results(i), prec))
      end do
      text = ''
      if (size(c) >= 8) text = c(8)%s
      call judge(where, c(7)%s, text, 'p coeffs coeffs_len prec out out_len count', code, got, d)
    case default
      ! function case p coeffs out_len error result
      cs = integers(list(c(4)%s))
      n = int(i8(c(5)%s), c_size_t)
      if (c(1)%s == 'newton_polygon') then
        allocate (vertices(n))
        code = rm_padic_newton_polygon(p, cs, size(cs, kind=c_size_t), vertices, n, count, d)
        do i = 1, count
          call add_item(got, num(int(vertices(i)%degree, c_int64_t)) // ':' // num(int(vertices(i)%valuation, c_int64_t)))
        end do
      else
        allocate (slopes(n))
        code = rm_padic_root_valuations(p, cs, size(cs, kind=c_size_t), slopes, n, count, d)
        do i = 1, count
          call add_item(got, num(slopes(i)%numerator) // ':' // num(slopes(i)%denominator) // ':' &
                        // num(int(slopes(i)%multiplicity, c_int64_t)))
        end do
      end if
      text = ''
      if (size(c) >= 7) text = c(7)%s
      call judge(where, c(6)%s, text, 'p coeffs coeffs_len out out_len count', code, got, d)
    end select
  end subroutine

  ! The status functions, the helpers, and rejected input with and without detail.
  subroutine check_helpers()
    type(rm_padic_value) :: good, bad, out
    type(rm_padic_error_detail) :: d
    type(rm_padic_int128) :: n
    integer(c_int32_t) :: code, kind
    character(14), parameter :: kinds(0:5) = [character(14) :: 'ok', 'invalid_input', 'no_value', &
                                             'null_pointer', 'panic', 'unknown_error']
    character(256) :: line
    integer :: unit, status
    do kind = 0, 5
      call expect(rm_padic_error_kind(kind + 256 * 7) == kind, 'error_kind')
      call expect(rm_padic_string(rm_padic_error_kind_name(kind)) == trim(kinds(kind)), 'error_kind_name')
    end do
    call expect(rm_padic_string(rm_padic_error_kind_name(99)) == 'unknown', 'error_kind_name 99')
    open (newunit=unit, file='../Cargo.toml', status='old', action='read')
    do
      read (unit, '(a)', iostat=status) line
      if (status /= 0 .or. index(line, 'version = "') == 1) exit
    end do
    close (unit)
    call expect(line == 'version = "' // rm_padic_string(rm_padic_version()) // '"', 'version')

    n = rm_padic_int128_from_i64(-5_c_int64_t)
    call expect(num128(n) == '-5', 'int128_from_i64')
    n = rm_padic_int128_from_u64(-1_c_int64_t)
    call expect(num128(n) == '18446744073709551615', 'int128_from_u64')

    ! 4 is not a prime: the call returns a code, leaves out alone and the program goes on.
    good = rm_padic_value(5_c_int64_t, 1_c_int64_t, 0, 2)
    bad = rm_padic_value(4_c_int64_t, 1_c_int64_t, 0, 2)
    out = good
    code = rm_padic_add(good, bad, out, d)
    call expect(code == RM_PADIC_INVALID_INPUT + 512 .and. d%code == code, 'invalid second argument')
    call expect(len(rm_padic_text(d%reason)) > 0 .and. show(out) == show(good), 'invalid reason and output')
    call expect(rm_padic_add(good, bad, out) == code, 'invalid without detail')
  end subroutine

end program replay
