; Encodes ntp_extras::check_in_due for (Some(start), None, now) over Millis = i64.
; Rust's i64::saturating_sub is clamp(now - start, MIN, MAX); Int arithmetic is exact.
; Expected output: unsat, unsat (each query asserts a counterexample to a property).
(set-logic ALL)
(define-fun MIN () Int (- 9223372036854775808))
(define-fun MAX () Int 9223372036854775807)
(define-fun C () Int 604800000)
(define-fun in-range ((x Int)) Bool (and (<= MIN x) (<= x MAX)))
(define-fun sat ((d Int)) Int (ite (> d MAX) MAX (ite (< d MIN) MIN d)))
(define-fun due ((s Int) (n Int)) Bool (>= (sat (- n s)) C))

(declare-const start Int)
(declare-const now Int)
(declare-const a Int)
(declare-const b Int)

; P1: due(start, now) <=> now - start >= C, exactly (no saturation artefacts).
(push)
(assert (and (in-range start) (in-range now)
             (not (= (due start now) (>= (- now start) C)))))
(check-sat)
(pop)

; P2: once due, a later time is still due.
(push)
(assert (and (in-range start) (in-range a) (in-range b) (<= a b)
             (due start a) (not (due start b))))
(check-sat)
(pop)
