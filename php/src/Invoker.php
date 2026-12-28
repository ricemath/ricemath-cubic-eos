<?php

declare(strict_types=1);

namespace RiceMath\CubicEos;

/** Runs one call that a generated spec describes: packs the arguments, calls C, reads the results. */
final class Invoker
{
    private \FFI $ffi;
    /** @var list<mixed> */
    private array $c = [];
    /** @var list<mixed> keeps the C memory alive until the call ends */
    private array $keep = [];
    /** @var list<array{string, string, mixed}> outputs: kind, name, C data */
    private array $outs = [];
    /** @var array<string, int> */
    private array $sizes = [];
    private int $last = 0;
    private int $inputs = 0;
    private int $outputs = 1;
    private ?\FFI\CData $detail = null;
    private ?\FFI\CData $note = null;

    private function __construct(\FFI $ffi)
    {
        $this->ffi = $ffi;
    }

    /** Make one call. `$spec` comes from the generated class; `$args` are the PHP arguments. */
    public static function call(array $spec, array $args): mixed
    {
        $self = new self(Library::ffi());
        $self->outputs = (int) $spec['k'];
        $next = 0;
        foreach ($spec['args'] as $token) {
            $next = $self->pack($token, $args, $next);
        }
        $name = $spec['fn'];
        $raw = $self->ffi->$name(...$self->c);
        if ($spec['ret'] === 'string') {
            return is_string($raw) ? $raw : \FFI::string($raw);
        }
        if ($spec['ret'] === 'int') {
            return (int) $raw;
        }
        if ((int) $raw !== 0) {
            throw CubicEosException::fromDetail((int) $raw, $self->detail);
        }

        return $self->collect();
    }

    private function pack(array $token, array $args, int $next): int
    {
        $kind = $token[0];
        $takes = ['int', 'real', 'reals', 'comps', 'comp', 'mixture', 'meas', 'mcomp', 'sin',
            'pvalue', 'pstd', 'pcorr'];
        $value = in_array($kind, $takes, true) ? ($args[$next] ?? null) : null;
        match ($kind) {
            'int' => $this->c[] = $this->integer($value),
            'real' => $this->c[] = $this->real($value),
            'len' => $this->c[] = $this->last,
            'detail' => $this->addDetail(),
            'reals' => $this->reals($token[1], $token[2], $value),
            'pvalue' => $this->reals($token[1], 'value', $value),
            'pstd' => $this->reals($token[1], 'std', $value),
            'pcorr' => $this->corr($token[1], $value),
            'comps' => $this->components($token[1], $token[2], $value),
            'comp' => $this->c[] = $this->component($token[1], $value),
            'mixture' => $this->mixture($token, $value),
            'meas' => $this->c[] = $this->measured($token[1], $value),
            'mcomp' => $this->measuredComponent($token[1], $value),
            'sin' => $this->structIn($token, $value),
            default => $this->output($token),
        };

        return in_array($kind, $takes, true) ? $next + 1 : $next;
    }

    private function integer(mixed $value): int
    {
        if (!is_int($value)) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'an integer argument is not an int');
        }

        return $value;
    }

    private function real(mixed $value): float
    {
        if (!is_int($value) && !is_float($value)) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'a number argument is not an int or a float');
        }

        return (float) $value;
    }

    private function addDetail(): void
    {
        $this->detail = $this->ffi->new('rm_cubiceos_error_detail');
        $this->c[] = \FFI::addr($this->detail);
    }

    /** Make a C array of reals from a PHP list. */
    private function array(string $ctype, array $list): \FFI\CData
    {
        $count = count($list);
        $data = $this->ffi->new($ctype . '[' . max(1, $count) . ']');
        $i = 0;
        foreach ($list as $item) {
            $data[$i++] = $this->real($item);
        }
        $this->keep[] = $data;
        $this->last = $count;

        return $data;
    }

    private function reals(string $ctype, string $name, mixed $value): void
    {
        if (!is_array($value)) {
            throw CubicEosException::of(ErrorKind::BadArgument, "the argument {$name} is not an array");
        }
        $this->c[] = $this->array($ctype, $value);
        $this->sizes[$name] = count($value);
        if ($name === 'value') {
            $this->inputs = count($value);
        }
    }

    private function corr(string $ctype, mixed $value): void
    {
        if ($value === null) {
            $this->c[] = null;

            return;
        }
        $flat = [];
        foreach ($value as $row) {
            array_push($flat, ...$row);
        }
        if (count($flat) !== $this->inputs * $this->inputs) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'corr must be an n by n matrix');
        }
        $this->c[] = $this->array($ctype, $flat);
    }

    private function fill(\FFI\CData $struct, mixed $value): void
    {
        if (!$value instanceof Component) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'a component argument is not a Component');
        }
        $struct->tc = $value->tc;
        $struct->pc = $value->pc;
        $struct->omega = $value->omega;
    }

    private function component(string $ctype, mixed $value): \FFI\CData
    {
        $struct = $this->ffi->new($ctype);
        $this->fill($struct, $value);
        $this->keep[] = $struct;

        return \FFI::addr($struct);
    }

    private function components(string $ctype, string $name, mixed $value): void
    {
        if (!is_array($value)) {
            throw CubicEosException::of(ErrorKind::BadArgument, "the argument {$name} is not an array");
        }
        $list = $this->componentArray($ctype, array_values($value));
        $this->c[] = $list;
        $this->sizes[$name] = count($value);
        $this->last = count($value);
    }

    private function componentArray(string $ctype, array $items): \FFI\CData
    {
        $data = $this->ffi->new($ctype . '[' . max(1, count($items)) . ']');
        foreach ($items as $i => $item) {
            $this->fill($data[$i], $item);
        }
        $this->keep[] = $data;

        return $data;
    }

    private function mixture(array $token, mixed $value): void
    {
        if (!$value instanceof Mixture) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'the mixture argument is not a Mixture');
        }
        $struct = $this->ffi->new($token[1]);
        $comps = $this->componentArray($token[2], array_values($value->components));
        $struct->comps = \FFI::addr($comps[0]);
        $struct->comps_len = count($value->components);
        $struct->family = $value->family;
        if ($value->kij === null) {
            $struct->kij = null;
            $struct->kij_len = 0;
        } else {
            $kij = $this->array($token[3], $value->kij);
            $struct->kij = \FFI::addr($kij[0]);
            $struct->kij_len = count($value->kij);
        }
        $this->keep[] = $struct;
        $this->c[] = \FFI::addr($struct);
    }

    private function measured(string $ctype, mixed $value): \FFI\CData
    {
        if (!$value instanceof Measured) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'a measured argument is not a Measured');
        }
        $struct = $this->ffi->new($ctype);
        $struct->value = $value->value;
        $struct->std_dev = $value->stdDev;

        return $struct;
    }

    private function measuredComponent(string $ctype, mixed $value): void
    {
        if (!$value instanceof MeasuredComponent) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'a component argument is not a MeasuredComponent');
        }
        $struct = $this->ffi->new($ctype);
        foreach (['tc', 'pc', 'omega'] as $field) {
            $struct->$field->value = $value->$field->value;
            $struct->$field->std_dev = $value->$field->stdDev;
        }
        $this->keep[] = $struct;
        $this->c[] = \FFI::addr($struct);
    }

    private function structIn(array $token, mixed $value): void
    {
        if (!$value instanceof Result) {
            throw CubicEosException::of(ErrorKind::BadArgument, 'a struct argument is not a Result');
        }
        $struct = $this->ffi->new($token[1]);
        foreach ($token[3] as [$field]) {
            $struct->$field = $value->get(self::camel($field));
        }
        $this->keep[] = $struct;
        $this->c[] = \FFI::addr($struct);
    }

    private function size(string $rule): int
    {
        $n = $this->sizes['x'] ?? $this->sizes['z'] ?? $this->sizes['y'] ?? $this->sizes['comps'] ?? $this->last;

        return match ($rule) {
            '3n' => 3 * $n,
            'n+1' => $n + 1,
            default => $n,
        };
    }

    private function output(array $token): void
    {
        $kind = $token[0];
        if ($kind === 'outr') {
            $count = $this->size($token[3]);
            $data = $this->ffi->new($token[1] . '[' . max(1, $count) . ']');
            $this->last = $count;
            if ($token[2] !== 'work') {
                $this->outs[] = [$kind, $token[2], [$data, $count]];
            }
            $this->c[] = $data;
        } elseif ($kind === 'out1') {
            $data = $this->ffi->new($token[1] . '[8]');
            $this->outs[] = [$kind, $token[2], [$data, $token[3]]];
            $this->c[] = $data;
        } elseif ($kind === 'outs') {
            $data = $this->ffi->new($token[1]);
            $this->outs[] = [$kind, $token[2], [$data, $token[3]]];
            $this->c[] = \FFI::addr($data);
        } elseif ($kind === 'mout') {
            $data = $this->ffi->new($token[1] . '[' . $token[3] . ']');
            $this->outs[] = [$kind, $token[2], [$data, $token[3]]];
            $this->c[] = $data;
        } elseif ($kind === 'pout') {
            $this->propagateOutput($token);
        } elseif ($kind === 'pnote') {
            $this->note = $this->ffi->new('int32_t[1]');
            $this->c[] = $this->note;
        } else {
            throw CubicEosException::of(ErrorKind::BadArgument, "unknown call token {$kind}");
        }
    }

    private function propagateOutput(array $token): void
    {
        $count = $token[2] === 'grad' ? $this->outputs * $this->inputs : $this->outputs;
        $data = $this->ffi->new($token[1] . '[' . max(1, $count) . ']');
        $this->outs[] = ['pout', $token[2], [$data, $count]];
        $this->c[] = $data;
    }

    private static function camel(string $name): string
    {
        return lcfirst(str_replace(' ', '', ucwords(str_replace('_', ' ', $name))));
    }

    private function collect(): mixed
    {
        if ($this->note !== null) {
            return $this->propagated();
        }
        $parts = [];
        foreach ($this->outs as [$kind, $name, $data]) {
            $parts[] = [$kind, $name, $this->read($kind, $data)];
        }
        if ($parts === []) {
            return null;
        }
        if (count($parts) === 1) {
            return $parts[0][0] === 'outs' ? new Result($parts[0][2]) : $parts[0][2];
        }
        $merged = [];
        foreach ($parts as [$kind, $name, $value]) {
            $merged = $kind === 'outs' ? array_merge($merged, $value) : array_merge($merged, [self::camel($name) => $value]);
        }

        return new Result($merged);
    }

    private function read(string $kind, array $data): mixed
    {
        [$cdata, $info] = $data;
        if ($kind === 'out1' || $kind === 'outr') {
            $count = $kind === 'out1' ? $info : $data[1];
            $list = [];
            for ($i = 0; $i < $count; $i++) {
                $list[] = (float) $cdata[$i];
            }

            return ($kind === 'out1' && $info === 1) ? $list[0] : $list;
        }
        if ($kind === 'mout') {
            $list = [];
            for ($i = 0; $i < $info; $i++) {
                $list[] = $this->uncertain($cdata[$i]);
            }

            return $info === 1 ? $list[0] : $list;
        }

        return $this->fields($cdata, $info);
    }

    private function uncertain(\FFI\CData $item): UncertainResult
    {
        $note = (int) $item->note;

        return new UncertainResult((float) $item->value, (float) $item->std_dev, $note, Cubiceos::noteText($note));
    }

    private function fields(\FFI\CData $struct, array $fields): array
    {
        $values = [];
        foreach ($fields as [$name, $kind]) {
            $key = self::camel($name);
            if (str_starts_with($kind, 'real:')) {
                $values[$key] = [];
                for ($i = 0; $i < (int) substr($kind, 5); $i++) {
                    $values[$key][] = (float) $struct->$name[$i];
                }
            } else {
                $values[$key] = $kind === 'int' ? (int) $struct->$name : (float) $struct->$name;
            }
        }

        return $values;
    }

    private function propagated(): Propagated
    {
        $got = [];
        foreach ($this->outs as [, $name, $data]) {
            $list = [];
            for ($i = 0; $i < $data[1]; $i++) {
                $list[] = (float) $data[0][$i];
            }
            $got[$name] = $list;
        }
        $note = (int) $this->note[0];

        return new Propagated(
            $got['value'],
            $got['std'],
            $this->inputs === 0 ? [] : array_chunk($got['grad'], $this->inputs),
            $note,
            Cubiceos::noteText($note),
        );
    }
}
