with Ricemath_Cubic_Eos.Eos;
with Ricemath_Cubic_Eos.Mixing;
with Ricemath_Cubic_Eos.Float_Ops;

package body Ricemath_Cubic_Eos.Residual
  with SPARK_Mode => Off
is
   package E is new Eos (Real, N);
   package M is new Mixing (Real, N);
   package Ops is new Float_Ops (Real);
   type Terms is record
      Params       : N.Mix_Params;
      Log, Lzb, Rt : Real;
   end record;
   function Get_Terms
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array;
      S       : out Terms) return Error;
   function Get_Terms
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array;
      S       : out Terms) return Error
   is
      Sum : constant N.Scalar_Result :=
        E.Check_Fractions ("x", X, M.Count (Mix));
      R   : N.Reduced;
   begin
      S := ((0.0, 0.0, 0.0), 0.0, 0.0, 0.0);
      if Sum.Kind /= Success then
         return Sum.Fault;
      end if;
      for I in 1 .. 3 loop
         declare
            V    : constant Real :=
              (case I is
                 when 1      => T,
                 when 2      => P,
                 when others => Z);
            Name : constant String :=
              (case I is
                 when 1      => "t",
                 when 2      => "p",
                 when others => "z");
         begin
            if not Ops.Is_Finite (V) or else V <= 0.0 then
               return Invalid (Name, "must be finite and greater than 0");
            end if;
         end;
      end loop;
      if Work'Length < Mix_Work * M.Count (Mix) then
         return Invalid ("work", "the slice is too short");
      end if;
      declare
         Fault : constant Error :=
           M.Mixture_Params (Mix, X, T, Work, S.Params);
      begin
         if Fault.Kind /= Success then
            return Fault;
         end if;
      end;
      R := M.Reduced (S.Params, T, P);
      if Z <= R.B then
         return Invalid ("z", "must be greater than B");
      end if;
      S.Log := E.Log_Term (R, Mix.Model, Z);
      S.Lzb := E.Ln_Z_Minus_B (R, Z);
      S.Rt := N.Gas_Constant * T;
      return (Success, 0, 0, "");
   end Get_Terms;
   function Residual_Enthalpy
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result
   is
      S : Terms;
      F : constant Error := Get_Terms (Mix, X, T, P, Z, Work, S);
   begin
      if F.Kind /= Success then
         return E.From_Error (F);
      end if;
      return
        E.Value
          (S.Rt
           * (Z - 1.0)
           + ((T * S.Params.Da_Dt - S.Params.A) * S.Log) / S.Params.B);
   end Residual_Enthalpy;
   function Residual_Entropy
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result
   is
      S : Terms;
      F : constant Error := Get_Terms (Mix, X, T, P, Z, Work, S);
   begin
      if F.Kind /= Success then
         return E.From_Error (F);
      end if;
      return
        E.Value
          (N.Gas_Constant * S.Lzb + (S.Params.Da_Dt * S.Log) / S.Params.B);
   end Residual_Entropy;
   function Residual_Gibbs
     (Mix     : N.Mixture;
      X       : N.Real_Array;
      T, P, Z : Real;
      Work    : in out N.Real_Array) return N.Scalar_Result
   is
      S : Terms;
      F : constant Error := Get_Terms (Mix, X, T, P, Z, Work, S);
   begin
      if F.Kind /= Success then
         return E.From_Error (F);
      end if;
      return
        E.Value
          ((S.Rt * (Z - 1.0) - (S.Params.A * S.Log) / S.Params.B)
           - S.Rt * S.Lzb);
   end Residual_Gibbs;
end Ricemath_Cubic_Eos.Residual;
