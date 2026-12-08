# frozen_string_literal: true

require 'rake/testtask'
require 'rb_sys/extensiontask'

gemspec = Gem::Specification.load('rlearning_ruby.gemspec')
RbSys::ExtensionTask.new('rlearning_ruby', gemspec) do |extension|
  extension.lib_dir = 'lib/rlearning_ruby'
end

Rake::TestTask.new do |test|
  test.libs << 'lib'
  test.pattern = 'test/**/*_test.rb'
end

task test: :compile
task default: :test
