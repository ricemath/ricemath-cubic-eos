with Ricemath_Cubic_Eos.Critical;

generic
   type Real is digits <>;
   with package N is new Numerics (Real);
package Ricemath_Cubic_Eos.Envelope with SPARK_Mode => Off is
   --  SPARK_Mode is Off: the continuation uses float arithmetic and math.
   --  Bubble keeps the liquid at the feed (the incipient phase is vapor);
   --  Dew keeps the vapor at the feed (the incipient phase is liquid).
   type Branch_Kind is (Bubble, Dew);
   --  Step is the signed largest log-coordinate predictor displacement
   --  (finite, nonzero, abs <= 1; positive first raises the temperature).
   --  Points counts the samples, seed included, and must be positive.
   type Envelope_Options is record
      Branch : Branch_Kind;
      Step   : Real;
      Points : Natural;
   end record;
   --  The bubble branch, step 1/32 and the stated number of points.
   function Default_Options (Points : Natural) return Envelope_Options;
   --  One converged point: T in K, P in Pa and the two compressibility
   --  factors.
   type Envelope_Point is record
      T        : Real;
      P        : Real;
      Z_Liquid : Real;
      Z_Vapor  : Real;
   end record;
   type Point_Array is array (Positive range <>) of Envelope_Point;
   --  Count of written points and the sample index (from 0) of the highest
   --  temperature and of the highest pressure (first on a tie).
   type Envelope_Summary is record
      Written         : Natural;
      Max_Temperature : Natural;
      Max_Pressure    : Natural;
   end record;
   --  Work entries for Count components: (n+2)^2 + 8(n+2) + 7n. A count
   --  too large gives Natural'Last.
   function Work_Size (Count : Natural) return Natural;
   --  The bubble branch of the feed Z from T0 in K with the default step and
   --  Out_Points'Length points. Incipient receives n fractions per point.
   function Phase_Envelope
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Work       : N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary) return Error;
   --  A finite regular branch segment by continuation from the saturation
   --  seed at T0 in K. Invalid_Input checks z, t, step, points, work, then
   --  out and incipient for each point. No_Convergence: a failed or singular
   --  step. On an error Summary holds the valid prefix.
   function Phase_Envelope_With_Options
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Options    : Envelope_Options;
      Work       : N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Envelope_Summary) return Error;
   package C is new Critical (Real, N);
   type Full_Envelope_Options is record
      Step   : Real := 1.0 / 32.0;
      Points : Natural := 64;
   end record;
   type Full_Envelope_Summary is record
      Written, Critical_Index       : Natural;
      Critical                      : C.Critical_Result;
      Max_Temperature, Max_Pressure : Envelope_Point;
   end record;
   --  Work is at least max(Work_Size(n), C.Work_Size(n)); arrays need
   --  2*Options.Points+1 points and n fractions per point. Positive Step <= 1.
   --  Joins bubble samples, the critical point, then reversed dew samples.
   --  Stops at the critical target; refines interior extrema by golden search.
   --  Errors name z, t, step, points, work, out or incipient; a branch that
   --  cannot reach the target returns No_Convergence with its valid prefix.
   function Full_Phase_Envelope
     (Mix        : N.Mixture;
      Z          : N.Real_Array;
      T0         : Real;
      Options    : Full_Envelope_Options;
      Work       : in out N.Real_Array;
      Out_Points : in out Point_Array;
      Incipient  : in out N.Real_Array;
      Summary    : out Full_Envelope_Summary) return Error;
end Ricemath_Cubic_Eos.Envelope;
