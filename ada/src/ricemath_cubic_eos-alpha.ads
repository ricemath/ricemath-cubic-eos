generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Alpha with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the formulas use float arithmetic, exp and ln.
   --  Port of alpha_derivs and pure_a_derivs of src/alpha.rs.
   type Form_Kind is (Rk_1949, Twu, Mathias_Copeman);
   --  Rk_1949: alpha = (T/Tc)^(-1/2). Twu: P1, P2, P3 are L, M, N.
   --  Mathias_Copeman: P1, P2, P3 are c1, c2, c3 (c2, c3 used for T < Tc).
   type Alpha_Form (Kind : Form_Kind := Rk_1949) is record
      P1, P2, P3 : Real := 0.0;
   end record;
   --  A value and its first and second derivatives with respect to T.
   type Derivs is record
      Value, D1, D2 : Real;
   end record;
   type Derivs_Result
     (Kind          : Status_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      case Kind is
         when Success =>
            Item : Derivs;

         when others =>
            Fault : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;
   --  alpha(T/Tc) and its T derivatives; D1 in 1/K, D2 in 1/K^2.
   --  Invalid_Input checks tc, t, then the form parameters (l, m, n or
   --  c1, c2, c3: each must be finite), then t when the Mathias-Copeman
   --  base is not > 0. No_Value: a result is not finite.
   function Alpha_Derivs
     (Form : Alpha_Form; Tc, T : Real) return Derivs_Result;
   --  a = ac alpha and its T derivatives; Pa m^6/mol^2, per K, per K^2.
   --  Invalid_Input checks tc, pc, omega, then as Alpha_Derivs.
   function Pure_A_Derivs
     (Model : Family; Comp : N.Component; T : Real; Form : Alpha_Form)
      return Derivs_Result;
   --  Pressure in Pa of a pure fluid from T in K and V in m^3/mol.
   --  Invalid_Input checks as Pure_A_Derivs, then v finite and > 0, then
   --  v > b. No_Value: a result is not finite.
   function Pressure_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, V  : Real;
      Form  : Alpha_Form) return N.Scalar_Result;
   --  Compressibility factor of a pure fluid at T in K and P in Pa for the
   --  chosen phase; dimensionless. Errors as Pure_A_Derivs, p finite and
   --  > 0, then those of Roots.Z_Phase.
   function Z_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Which : Phase;
      Form  : Alpha_Form) return N.Scalar_Result;
   --  ln phi of a pure fluid at T in K and P in Pa; Z receives the
   --  compressibility factor. Errors as Z_Alpha. Z is 0.0 on an error.
   function Ln_Phi_Alpha
     (Model : Family;
      Comp  : N.Component;
      T, P  : Real;
      Which : Phase;
      Form  : Alpha_Form;
      Z     : out Real) return N.Scalar_Result;
   --  Mixture forms. One alpha form for each component; Work needs
   --  Alpha_Work*n entries. Port of mixture_*_alpha of src/alpha.rs.
   Alpha_Work : constant Positive := 2;
   type Form_Array is array (Positive range <>) of Alpha_Form;
   --  Pressure in Pa of a mixture at T in K and V in m^3/mol. Invalid_Input
   --  checks x, t, forms, work, the component errors, v finite and > 0, then
   --  v > b. No_Value: a result is not finite.
   function Mixture_Pressure_Alpha
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, V  : Real;
      Work  : in out N.Real_Array) return N.Scalar_Result;
   --  Compressibility factor of a mixture; dimensionless. Errors as
   --  Mixture_Pressure_Alpha, p finite and > 0, then Roots.Z_Phase.
   function Mixture_Z_Alpha
     (Mix   : N.Mixture;
      Forms : Form_Array;
      X     : N.Real_Array;
      T, P  : Real;
      Which : Phase;
      Work  : in out N.Real_Array) return N.Scalar_Result;
   --  ln phi of each component into Output (n entries); Z receives the
   --  compressibility factor. Errors as Mixture_Z_Alpha, then out too short.
   function Mixture_Ln_Phi_Alpha
     (Mix    : N.Mixture;
      Forms  : Form_Array;
      X      : N.Real_Array;
      T, P   : Real;
      Which  : Phase;
      Work   : in out N.Real_Array;
      Output : in out N.Real_Array;
      Z      : out Real) return Error;
end Ricemath_Cubic_Eos.Alpha;
