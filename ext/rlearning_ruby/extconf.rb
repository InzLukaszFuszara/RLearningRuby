# frozen_string_literal: true

require 'mkmf'
require 'rb_sys/mkmf'

create_rust_makefile('rlearning_ruby/rlearning_ruby') do |config|
  config.extra_cargo_args = ['--locked']
end
