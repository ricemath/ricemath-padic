program demo
  use, intrinsic :: iso_c_binding
  use ricemath_padic
  implicit none
  type(rm_padic_value) :: third, sixth, total, zero, out
  type(rm_padic_int128) :: top, bottom
  type(rm_padic_error_detail) :: detail
  integer(c_int32_t) :: code

  ! 1/3 and 1/6 as 7-adic numbers with 8 digits.
  code = rm_padic_from_rational(7_c_int64_t, rm_padic_int128_from_i64(1_c_int64_t), &
                                rm_padic_int128_from_i64(3_c_int64_t), 8, third)
  if (code /= RM_PADIC_OK) error stop 'from_rational failed'
  code = rm_padic_from_rational(7_c_int64_t, rm_padic_int128_from_i64(1_c_int64_t), &
                                rm_padic_int128_from_i64(6_c_int64_t), 8, sixth)
  if (code /= RM_PADIC_OK) error stop 'from_rational failed'

  code = rm_padic_add(third, sixth, total)
  if (code /= RM_PADIC_OK) error stop 'add failed'
  print '(a,i0,a,i0,a,i0)', 'sum: valuation ', total%val, ', unit ', total%unit, ', digits ', total%prec

  code = rm_padic_to_rational(total, top, bottom)
  if (code /= RM_PADIC_OK) error stop 'to_rational failed'
  ! These two numbers are small, so the low half holds all of each one.
  print '(a,i0,a,i0)', 'as a fraction: ', top%lo, '/', bottom%lo

  ! Division by zero: the call returns a code and the program goes on.
  code = rm_padic_zero(7_c_int64_t, 8, zero)
  if (code /= RM_PADIC_OK) error stop 'zero failed'
  code = rm_padic_div(third, zero, out, detail)
  print '(3a)', 'divide by zero: ', rm_padic_string(rm_padic_error_kind_name(code)), &
    ' (' // rm_padic_text(detail%reason) // ')'
end program demo
