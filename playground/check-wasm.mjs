// The browser page and CI exercise the same web bindings after initialization.
export function checkWasm(ucum) {
    function equal(label, actual, expected) {
        if (actual !== expected) {
            throw new Error(`${label} expected ${expected}, got ${actual}`);
        }
    }

    function rejects(run, code, expression, position) {
        try {
            run();
        } catch (error) {
            equal('Error code', error.code, code);
            equal('Error message', typeof error.message, 'string');
            equal('Suggestions', Array.isArray(error.suggestions), true);
            equal('Context', Array.isArray(error.context), true);
            if (expression !== undefined) {
                equal('Expression', error.expression, expression);
                equal('Byte offset', error.position, position);
            }
            return;
        }
        throw new Error(`Expected ${code} but the operation succeeded`);
    }

    equal('Concentration', ucum.validate('mg/dL'), true);
    equal('Mass per volume', ucum.convert(25, 'mg/dL', 'g/L'), 0.25);
    equal('Speed', ucum.convert(90, 'km/h', 'm/s'), 25);
    equal('Temperature', ucum.convert(32, '[degF]', 'Cel'), 0);
    equal('Power', ucum.comparable('W', 'J/s'), true);
    const force = ucum.get_canonical('N');
    equal('Exact force factor', force.factor_exact, '1000');
    equal('Dimension order', force.dimension.join(','), '1,-2,1,0,0,0,0');
    equal('Area exponent', ucum.multiply_units('m', 'm').dimension[0], 2);
    equal('Cancelled units', ucum.divide_units('m', 'm').is_dimensionless, true);
    equal('Temperature offset', ucum.analyze('Cel').offset_exact, '273.15');
    const [atom, exponent] = ucum.analyze('[IU]/mL').arbitrary[0];
    equal('Arbitrary atom', atom, '[iU]');
    equal('Arbitrary exponent', exponent, 1);

    const pascal = ucum.get_unit_info('Pa');
    equal('Pressure unit', pascal.property, 'pressure');
    for (const result of [ucum.search('pascal'), ucum.list_units('pressure')]) {
        const found = result.units.find(unit => unit.code === 'Pa');
        equal('Pascal name', found?.display_name, pascal.display_name);
    }
    for (const power of [1000, -1000]) {
        const analysis = ucum.analyze(`10*${power}`);
        equal('Out-of-range factor', analysis.factor, undefined);
        equal('Exact factor', analysis.factor_exact, `1e${power}`);
    }
    rejects(() => ucum.get_unit_info('??'), 'unit_not_found');
    rejects(() => ucum.validate('mg/qq'), 'unit_not_found', 'mg/qq', 3);
    rejects(() => ucum.validate('m//s'), 'invalid_expression', 'm//s', 2);
    rejects(() => ucum.convert(1, 'm', 'g'), 'dimension_mismatch');
    rejects(() => ucum.convert(NaN, 'm', 'm'), 'non_finite_value');
}
