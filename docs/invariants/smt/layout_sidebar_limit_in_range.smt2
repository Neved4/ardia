(set-logic LIRA)
(set-info :status unsat)
(declare-const w Real)
(define-fun clampr ((v Real)) Real (ite (< v 160.0) 160.0 (ite (> v 400.0) 400.0 v)))
(define-fun limit ((w Real)) Real
  (ite (> w 0.0) (clampr (to_real (to_int (- w 310.0)))) 400.0))
(assert (not (and (<= 160.0 (limit w)) (<= (limit w) 400.0))))
(check-sat)
