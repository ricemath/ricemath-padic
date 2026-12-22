package com.ricemath.padic;

/** A native failure, including the caller-owned C error detail. */
public final class PadicException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Error categories defined by the C ABI. */
    public enum Kind {
        /** Invalid argument. */ INVALID_INPUT,
        /** No representable result. */ NO_VALUE,
        /** Null C pointer. */ NULL_POINTER,
        /** Contained native panic. */ PANIC,
        /** Unrecognized error. */ UNKNOWN_ERROR
    }

    /** Copied fields of rm_padic_error_detail. Flags identify optional fields.
     * @param code encoded C error
     * @param set optional-field flags
     * @param expected expected unsigned integer bits
     * @param found actual unsigned integer bits
     * @param index unsigned index bits
     * @param expectedValue expected floating value
     * @param foundValue actual floating value
     * @param field core argument name
     * @param reason explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable { }

    /** Copied native category. */
    private final Kind kind;
    /** Serializable snapshot of native detail. */
    private final Detail detail;

    PadicException(Detail detail) {
        super(kindOf(detail.code()) + ": " + detail.field() + ": " + detail.reason()
            + " [" + detail + "]");
        this.kind = kindOf(detail.code());
        this.detail = detail;
    }

    static Kind kindOf(int code) {
        return switch (code & 255) {
            case 1 -> Kind.INVALID_INPUT;
            case 2 -> Kind.NO_VALUE;
            case 3 -> Kind.NULL_POINTER;
            case 4 -> Kind.PANIC;
            default -> Kind.UNKNOWN_ERROR;
        };
    }

    /** Returns the error category.
     * @return category */
    public Kind kind() { return kind; }
    /** Returns all copied C detail fields.
     * @return error detail */
    public Detail detail() { return detail; }
}
