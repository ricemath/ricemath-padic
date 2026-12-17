! Fortran binding of the C library ricemath-padic (capi/include/ricemath_padic.h).
! Each function has the name and the argument order of the C function.
! Unsigned C integers are signed Fortran integers with the same bits.
! The detail argument is optional.
module ricemath_padic
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_PADIC_OK = 0
  integer(c_int32_t), parameter :: RM_PADIC_INVALID_INPUT = 1
  integer(c_int32_t), parameter :: RM_PADIC_NO_VALUE = 2
  integer(c_int32_t), parameter :: RM_PADIC_NULL_POINTER = 3
  integer(c_int32_t), parameter :: RM_PADIC_PANIC = 4
  integer(c_int32_t), parameter :: RM_PADIC_UNKNOWN_ERROR = 5
  integer(c_int64_t), parameter :: RM_PADIC_MAX_MODULUS = 4611686018427387904_c_int64_t
  integer(c_int32_t), parameter :: RM_PADIC_MAX_VALUATION = 1073741824
  integer(c_int32_t), parameter :: RM_PADIC_DETAIL_EXPECTED = 1
  integer(c_int32_t), parameter :: RM_PADIC_DETAIL_FOUND = 2
  integer(c_int32_t), parameter :: RM_PADIC_DETAIL_INDEX = 4
  integer(c_int32_t), parameter :: RM_PADIC_DETAIL_EXPECTED_VALUE = 8
  integer(c_int32_t), parameter :: RM_PADIC_DETAIL_FOUND_VALUE = 16

  type, bind(c) :: rm_padic_error_detail
    integer(c_int32_t) :: code = 0
    integer(c_int32_t) :: set = 0
    integer(c_int64_t) :: expected = 0
    integer(c_int64_t) :: found = 0
    integer(c_int64_t) :: index = 0
    real(c_double) :: expected_value = 0
    real(c_double) :: found_value = 0
    character(kind=c_char) :: field(32) = c_null_char
    character(kind=c_char) :: reason(128) = c_null_char
  end type rm_padic_error_detail

  type, bind(c) :: rm_padic_value
    integer(c_int64_t) :: p = 0
    integer(c_int64_t) :: unit = 0
    integer(c_int32_t) :: val = 0
    integer(c_int32_t) :: prec = 0
  end type rm_padic_value

  type, bind(c) :: rm_padic_int128
    integer(c_int64_t) :: lo = 0
    integer(c_int64_t) :: hi = 0
  end type rm_padic_int128

  type, bind(c) :: rm_padic_vertex
    integer(c_int32_t) :: degree = 0
    integer(c_int32_t) :: valuation = 0
  end type rm_padic_vertex

  type, bind(c) :: rm_padic_root_valuation
    integer(c_int64_t) :: numerator = 0
    integer(c_int64_t) :: denominator = 0
    integer(c_int32_t) :: multiplicity = 0
  end type rm_padic_root_valuation

  interface
    integer(c_int32_t) function rm_padic_add(a, b, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: a, b
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_sub(a, b, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: a, b
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_mul(a, b, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: a, b
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_div(a, b, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: a, b
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_neg(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_inverse(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_log(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_exp(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_morita_gamma(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_sqrt(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_pow(x, e, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int64_t), value :: e
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_is_square(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_teichmuller(p, a, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, a
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_from_integer(p, n, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      type(rm_padic_int128), intent(in) :: n
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_from_rational(p, num, den, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      type(rm_padic_int128), intent(in) :: num, den
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_new(p, val, unit, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int32_t), value :: val
      integer(c_int64_t), value :: unit
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_zero(p, absolute_precision, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int32_t), value :: absolute_precision
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_valuation(p, n, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      type(rm_padic_int128), intent(in) :: n
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_rational_valuation(p, num, den, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      type(rm_padic_int128), intent(in) :: num, den
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_factorial_valuation(p, n, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n
      integer(c_int64_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_binomial_valuation(p, n, k, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n, k
      integer(c_int64_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_padic_abs(p, num, den, out_num, out_den, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      type(rm_padic_int128), intent(in) :: num, den
      type(rm_padic_int128), intent(inout) :: out_num, out_den
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_digits(x, out, out_len, count, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_from_digits(p, val, digits, digits_len, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int32_t), value :: val
      integer(c_int64_t), intent(in) :: digits(*)
      integer(c_size_t), value :: digits_len
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_to_rational(x, out_num, out_den, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_int128), intent(inout) :: out_num, out_den
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_roots_mod_p(p, coeffs, coeffs_len, out, out_len, count, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int64_t), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_hensel_lift(p, coeffs, coeffs_len, a0, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int64_t), value :: a0
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_simple_roots(p, coeffs, coeffs_len, prec, out, out_len, count, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_error_kind(code) bind(c)
      import
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function rm_padic_error_kind_name(code) bind(c)
      import
      integer(c_int32_t), value :: code
    end function
    type(c_ptr) function rm_padic_version() bind(c)
      import
    end function
    integer(c_int32_t) function rm_padic_mahler_coefficients(values, len, out, out_len, count, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: values(*)
      integer(c_size_t), value :: len
      type(rm_padic_value), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_mahler_values(values, len, out, out_len, count, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: values(*)
      integer(c_size_t), value :: len
      type(rm_padic_value), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_hensel_lift_general(p, coeffs, coeffs_len, a0, k, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int64_t), value :: a0
      integer(c_int32_t), value :: k, prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_newton_polygon(p, coeffs, coeffs_len, out, out_len, count, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      type(rm_padic_vertex), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_root_valuations(p, coeffs, coeffs_len, out, out_len, count, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      type(rm_padic_root_valuation), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_roots_in_zp(p, coeffs, coeffs_len, prec, out, out_len, count, detail) bind(c)
      import
      integer(c_int64_t), value :: p
      integer(c_int64_t), intent(in) :: coeffs(*)
      integer(c_size_t), value :: coeffs_len
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(inout) :: count
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_factorial_unit(p, n, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_factorial_padic(p, n, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_binomial_padic(p, n, k, prec, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n, k
      integer(c_int32_t), value :: prec
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_principal_unit(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_unit_power(x, a, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x, a
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_principal_root(x, n, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int64_t), value :: n
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_nth_root_count(p, n, out, detail) bind(c)
      import
      integer(c_int64_t), value :: p, n
      integer(c_int64_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_is_nth_power(x, n, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int64_t), value :: n
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_nth_root(x, n, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      integer(c_int64_t), value :: n
      type(rm_padic_value), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_hilbert_symbol(a, b, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: a, b
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_square_class(x, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: x
      type(rm_padic_int128), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_form_discriminant(diag, diag_len, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: diag(*)
      integer(c_size_t), value :: diag_len
      type(rm_padic_int128), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_hasse_invariant(diag, diag_len, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: diag(*)
      integer(c_size_t), value :: diag_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
    integer(c_int32_t) function rm_padic_is_isotropic(diag, diag_len, out, detail) bind(c)
      import
      type(rm_padic_value), intent(in) :: diag(*)
      integer(c_size_t), value :: diag_len
      integer(c_int32_t), intent(inout) :: out
      type(rm_padic_error_detail), intent(inout), optional :: detail
    end function
  end interface

contains

  ! The 128-bit integer with the value of a signed 64-bit integer.
  pure function rm_padic_int128_from_i64(v) result(n)
    integer(c_int64_t), intent(in) :: v
    type(rm_padic_int128) :: n
    n%lo = v
    n%hi = 0
    if (v < 0) n%hi = -1
  end function

  ! The 128-bit integer with the value of an unsigned 64-bit integer (same bits).
  pure function rm_padic_int128_from_u64(v) result(n)
    integer(c_int64_t), intent(in) :: v
    type(rm_padic_int128) :: n
    n%lo = v
    n%hi = 0
  end function

  ! Text of a C character array, such as detail%field or detail%reason.
  pure function rm_padic_text(chars) result(text)
    character(kind=c_char), intent(in) :: chars(:)
    character(:), allocatable :: text
    integer :: i
    text = ''
    do i = 1, size(chars)
      if (chars(i) == c_null_char) exit
      text = text // chars(i)
    end do
  end function

  ! Text of a static C string, such as rm_padic_version().
  function rm_padic_string(address) result(text)
    type(c_ptr), intent(in) :: address
    character(:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    call c_f_pointer(address, chars, [128])
    text = rm_padic_text(chars)
  end function

end module ricemath_padic
