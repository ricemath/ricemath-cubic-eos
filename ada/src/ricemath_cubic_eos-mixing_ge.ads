generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Mixing_Ge with SPARK_Mode => Off is
   --  Float arithmetic is outside SPARK. Formulas: src/mixing_ge.rs.
   type Method_Kind is (Vdw, Huron_Vidal, Wong_Sandler);
   --  Ka, Kb, Kc are empty or n*n finite arrays with zero diagonal;
   --  asymmetric kij(T) = Ka + Kb*T + Kc/T is allowed, and must be < 1.
   --  X is normalized internally; T in K, Ge in J/mol, Ln_Gamma dimensionless.
   --  Work needs 4*n entries; its first 2*n hold the partial a and b terms.
   --  Params.A in Pa m^6/mol^2, Params.B in m^3/mol; Da_Dt is zero.
   --  Invalid_Input: components, matrices, x, t, ge, ln_gamma, work or kij.
   --  No_Value: nonfinite or nonpositive mixed parameters.
   function Ge_Params
     (Method        : Method_Kind;
      Model         : Family;
      Comps         : N.Component_Array;
      Ka, Kb, Kc, X : N.Real_Array;
      T, Ge         : Real;
      Ln_Gamma      : N.Real_Array;
      Work          : in out N.Real_Array;
      Params        : out N.Mix_Params) return Error;
   --  Same inputs and errors as Ge_Params, then positive P in Pa,
   --  a phase root, and Output with n entries. Z receives that root.
   --  Output contains dimensionless natural log fugacity coefficients.
   function Ge_Ln_Phi
     (Method        : Method_Kind;
      Model         : Family;
      Comps         : N.Component_Array;
      Ka, Kb, Kc, X : N.Real_Array;
      T, P          : Real;
      Which         : Phase;
      Ge            : Real;
      Ln_Gamma      : N.Real_Array;
      Work, Output  : in out N.Real_Array;
      Z             : out Real) return Error;
end Ricemath_Cubic_Eos.Mixing_Ge;
