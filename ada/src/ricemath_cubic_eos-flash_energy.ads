generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Flash_Energy with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the flash uses float arithmetic and library math.
   --  Ideal-gas Cp(T) = sum Coefficients(k) T^(k-1), in J/(mol K).
   --  Coefficients must be nonempty and finite. T_Ref is positive K, P_Ref
   --  positive Pa, H_Ref finite J/mol, S_Ref finite J/(mol K).
   type Ideal_Cp is record
      Coefficients : N.Real_View;
      T_Ref        : Real;
      P_Ref        : Real;
      H_Ref        : Real;
      S_Ref        : Real;
   end record;
   type Ideal_Cp_Array is array (Positive range <>) of Ideal_Cp;
   --  P in Pa, Target in J/mol (PH) or J/(mol K) (PS); the temperature
   --  search interval is the closed range T_Min .. T_Max with 0 < T_Min.
   type Energy_Input is record
      P      : Real;
      Target : Real;
      T_Min  : Real;
      T_Max  : Real;
   end record;
   --  Temperature in K and the equilibrium flash. A saturated pure state has
   --  zero iterations.
   type Energy_Flash is record
      T     : Real;
      Equil : N.Flash;
   end record;
   --  Find T and the phase split at pressure P and molar enthalpy Target.
   --  Z is the feed (normalized). Work needs Flash_Work*n entries; X and Y
   --  (n entries each) receive the compositions. Invalid_Input checks z, one
   --  Cp per component, the Cp fields, p, target, t_min, t_max, work, x, y in
   --  order; errors of the mixture, roots and Ln_Phi pass through. No_Value:
   --  nonfinite result or a target not bracketed. No_Convergence: 128 steps
   --  or the temperature resolution used. A pure target in the saturation
   --  dome uses the lever rule.
   function Ph_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Ideal  : Ideal_Cp_Array;
      Input  : Energy_Input;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out Energy_Flash) return Error;
   --  The same for a molar entropy Target in J/(mol K). The ideal-mixture
   --  entropy includes the mixing and pressure terms.
   function Ps_Flash
     (Mix    : N.Mixture;
      Z      : N.Real_Array;
      Ideal  : Ideal_Cp_Array;
      Input  : Energy_Input;
      Work   : in out N.Real_Array;
      X, Y   : in out N.Real_Array;
      Result : out Energy_Flash) return Error;
end Ricemath_Cubic_Eos.Flash_Energy;
